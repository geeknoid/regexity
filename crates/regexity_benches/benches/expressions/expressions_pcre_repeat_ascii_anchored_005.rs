//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_anchored_005";
regexity::regex!(
    Native0,
    "^[0-9]{1,2}:[0-9]{1,2}:[0-9]{1,2}$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[0-9]{1,2}:[0-9]{1,2}:[0-9]{1,2}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\A[0-9]{4}-[0-9]{2}-[0-9]{2}\\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\A[0-9]{4}-[0-9]{2}-[0-9]{2}\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^[a-zA-Z0-9_.-]*$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^[a-zA-Z0-9_.-]*$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^[\\x20-\\x7E]*$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^[\\x20-\\x7E]*$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^[\\x00-\\x7F]*\\z", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^[\\x00-\\x7F]*\\z", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\A[\\x21-\\x7E]*\\z", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\A[\\x21-\\x7E]*\\z", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^[0-9a-zA-Z_.]*$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^[0-9a-zA-Z_.]*$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^[0-9a-zA-Z\\.\\$\\_\\-]*$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^[0-9a-zA-Z\\.\\$\\_\\-]*$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^[+0-9. ()\\/-]*$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^[+0-9. ()\\/-]*$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^[a-zA-Z0-9-_]*$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^[a-zA-Z0-9-_]*$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^[a-z0-9@_\\.\\-]*$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^[a-z0-9@_\\.\\-]*$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^[0-9a-f:.]*$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^[0-9a-f:.]*$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[a-zA-Z0-9_-]*$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[a-zA-Z0-9_-]*$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\A[[:space:]]*\\z", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\A[[:space:]]*\\z", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^[\\x20-\\x7e]*$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^[\\x20-\\x7e]*$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^[0-9a-zA-Z-_]*$", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^[0-9a-zA-Z-_]*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^[0-9.a-e:.]*$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^[0-9.a-e:.]*$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^[\\x00-\\x08\\x0B\\x0C\\x0E-\\x7F]*$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^[\\x00-\\x08\\x0B\\x0C\\x0E-\\x7F]*$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^[a-zA-Z0-9\\_]*$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^[a-zA-Z0-9\\_]*$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[A-Za-z0-9+\\/]*={0,2}$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[A-Za-z0-9+\\/]*={0,2}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^[0:]*:ffff:", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^[0:]*:ffff:", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^[a-z:]*url\\(", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^[a-z:]*url\\(", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^[0-9]*\\.format$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^[0-9]*\\.format$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^[a-z_\\-0-9]*\\.php$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^[a-z_\\-0-9]*\\.php$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^[a-z0-9_.-]*\\.php$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^[a-z0-9_.-]*\\.php$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\A([A-Z]:)?/", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\A([A-Z]:)?/", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(\\.\\.\\.)?&?\\$[A-Za-z0-9_]+,?$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^(\\.\\.\\.)?&?\\$[A-Za-z0-9_]+,?$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^[0-9]{0,13}$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^[0-9]{0,13}$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^[0-9]{0,12}$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^[0-9]{0,12}$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^[+-]?[0-9]+$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^[+-]?[0-9]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^[+-]?[eE0-9\\t \\.]+$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^[+-]?[eE0-9\\t \\.]+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^[\\-+]?[0-9]+$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^[\\-+]?[0-9]+$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11065usize,
        id: "82d5a07c94784806",
        pattern: "^[0-9]{1,2}:[0-9]{1,2}:[0-9]{1,2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 7104usize,
        id: "ae145e3df1fa194c",
        pattern: "\\A[0-9]{4}-[0-9]{2}-[0-9]{2}\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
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
        index: 11532usize,
        id: "1b0c04ee603b4e59",
        pattern: "^[a-zA-Z0-9_.-]*$",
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
        index: 11309usize,
        id: "2b1b74dad6350ed4",
        pattern: "^[\\x20-\\x7E]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/WebLink/LinkTemplateHeaderSerializer.php",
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
        index: 11307usize,
        id: "40679037b96c8b25",
        pattern: "^[\\x00-\\x7F]*\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/_idna.pm",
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
        index: 7125usize,
        id: "50f24a3611e12048",
        pattern: "\\A[\\x21-\\x7E]*\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Handler/HostValidator.php",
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
        index: 11126usize,
        id: "5da92b0ca75966ee",
        pattern: "^[0-9a-zA-Z_.]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/API/Renderer/Json.php",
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
        index: 11116usize,
        id: "80ccee5a14012d05",
        pattern: "^[0-9a-zA-Z\\.\\$\\_\\-]*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane_core/lib/fastlane_core/itunes_transporter.rb",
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
        index: 10980usize,
        id: "8ff5580186956f8f",
        pattern: "^[+0-9. ()\\/-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11497usize,
        id: "9de49b8a2baea28d",
        pattern: "^[a-zA-Z0-9-_]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11449usize,
        id: "a9a4e5e8255b3be9",
        pattern: "^[a-z0-9@_\\.\\-]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Emoji/EmojiTransliterator.php",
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
        index: 11078usize,
        id: "ab97f36af17050b9",
        pattern: "^[0-9a-f:.]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Hostname.php",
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
        index: 11529usize,
        id: "cbaaf63e21a30ea5",
        pattern: "^[a-zA-Z0-9_-]*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/dsl/toml.rb",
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
        index: 7117usize,
        id: "d234563bb1eea954",
        pattern: "\\A[[:space:]]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activesupport/lib/active_support/core_ext/object/blank.rb",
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
        index: 11312usize,
        id: "d62f33cd9ac5c9b4",
        pattern: "^[\\x20-\\x7e]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpFoundation/HeaderUtils.php",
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
        index: 11113usize,
        id: "d83f6ac7f58cb8ed",
        pattern: "^[0-9a-zA-Z-_]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11024usize,
        id: "e9cb625e7357e35c",
        pattern: "^[0-9.a-e:.]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Hostname.php",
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
        index: 11306usize,
        id: "fbc91aedf275c23a",
        pattern: "^[\\x00-\\x08\\x0B\\x0C\\x0E-\\x7F]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Header/ParameterizedHeader.php",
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
        index: 11515usize,
        id: "fe69f7ea227f6cf6",
        pattern: "^[a-zA-Z0-9\\_]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/Command/CreateMigrationCommand.php",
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
        index: 11170usize,
        id: "a0b291690cc8268e",
        pattern: "^[A-Za-z0-9+\\/]*={0,2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/php-ai-client/src/Files/DTO/File.php",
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
        index: 11129usize,
        id: "28e7a3bcebc2d547",
        pattern: "^[0:]*:ffff:",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 11479usize,
        id: "71d32bbd50e4e9d8",
        pattern: "^[a-z:]*url\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 11042usize,
        id: "67f1cea36f4991f6",
        pattern: "^[0-9]*\\.format$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/text/src/Plugin/Field/FieldWidget/TextfieldWidget.php",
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
        index: 11662usize,
        id: "b12af1b3b7032ff3",
        pattern: "^[a-z_\\-0-9]*\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/system/widgets/Changelog.php",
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
        index: 11473usize,
        id: "d6cf0649880d0dc9",
        pattern: "^[a-z0-9_.-]*\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Meta.php",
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
        index: 7030usize,
        id: "7f8c5e1f9312fe4f",
        pattern: "\\A([A-Z]:)?/",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/path_util.rb",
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
        index: 9898usize,
        id: "f73a6ff242190f7f",
        pattern: "^(\\.\\.\\.)?&?\\$[A-Za-z0-9_]+,?$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/FunctionLikeDocblockParser.php",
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
        index: 11062usize,
        id: "5e403e3724adfced",
        pattern: "^[0-9]{0,13}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 11061usize,
        id: "6902e5372b5e8e0e",
        pattern: "^[0-9]{0,12}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 10971usize,
        id: "18d58f24a067fd79",
        pattern: "^[+-]?[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/guzzle/guzzle/blob/7b7b04a0f5a548bfe9ced4b56f5661deee229ac3/src/Cookie/SetCookie.php",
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
        index: 10974usize,
        id: "81605ba201ad8917",
        pattern: "^[+-]?[eE0-9\\t \\.]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Xmlrpc.php",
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
        index: 11233usize,
        id: "ad8ffab20bebcf21",
        pattern: "^[\\-+]?[0-9]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
    fn setup_native_82d5a07c94784806(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_82D5A07C94784806,
        GROUP_NAME,
        "count_pcre_0_9_1_2_82d5a07c94784806"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_82d5a07c94784806)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_82d5a07c94784806)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_82d5a07c94784806)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_82d5a07c94784806)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_82d5a07c94784806)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_82d5a07c94784806)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_82d5a07c94784806)]
    #[bench::zero_run(args = (7usize), setup = setup_native_82d5a07c94784806)]
    #[bench::space_run(args = (8usize), setup = setup_native_82d5a07c94784806)]
    #[bench::newline_run(args = (9usize), setup = setup_native_82d5a07c94784806)]
    #[bench::alternating(args = (10usize), setup = setup_native_82d5a07c94784806)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_82d5a07c94784806)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_82d5a07c94784806)]
    fn native_82d5a07c94784806(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_82d5a07c94784806"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_82d5a07c94784806(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_82D5A07C94784806,
        GROUP_NAME,
        "count_rust_0_9_1_2_82d5a07c94784806"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::space_run(args = (8usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::alternating(args = (10usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_82d5a07c94784806)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_82d5a07c94784806)]
    fn rust_82d5a07c94784806(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_82d5a07c94784806"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_82d5a07c94784806(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_82D5A07C94784806,
        GROUP_NAME,
        "count_rust_0_9_1_2_82d5a07c94784806"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_82d5a07c94784806)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_82d5a07c94784806)]
    fn reference_82d5a07c94784806(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_82d5a07c94784806"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae145e3df1fa194c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE145E3DF1FA194C,
        GROUP_NAME,
        "count_rust_a_0_9_4_ae145e3df1fa194c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae145e3df1fa194c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae145e3df1fa194c)]
    fn rust_ae145e3df1fa194c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae145e3df1fa194c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae145e3df1fa194c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE145E3DF1FA194C,
        GROUP_NAME,
        "count_rust_a_0_9_4_ae145e3df1fa194c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae145e3df1fa194c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae145e3df1fa194c)]
    fn reference_ae145e3df1fa194c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae145e3df1fa194c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b0c04ee603b4e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B0C04EE603B4E59,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_1b0c04ee603b4e59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b0c04ee603b4e59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b0c04ee603b4e59)]
    fn native_1b0c04ee603b4e59(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b0c04ee603b4e59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b0c04ee603b4e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B0C04EE603B4E59,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b0c04ee603b4e59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b0c04ee603b4e59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b0c04ee603b4e59)]
    fn rust_1b0c04ee603b4e59(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b0c04ee603b4e59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b0c04ee603b4e59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B0C04EE603B4E59,
        GROUP_NAME,
        "count_rust_a_za_z0_9_1b0c04ee603b4e59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b0c04ee603b4e59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b0c04ee603b4e59)]
    fn reference_1b0c04ee603b4e59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b0c04ee603b4e59"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b1b74dad6350ed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B1B74DAD6350ED4,
        GROUP_NAME,
        "count_pcre_x20_x7e_2b1b74dad6350ed4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b1b74dad6350ed4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b1b74dad6350ed4)]
    fn native_2b1b74dad6350ed4(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b1b74dad6350ed4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b1b74dad6350ed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B1B74DAD6350ED4,
        GROUP_NAME,
        "count_rust_x20_x7e_2b1b74dad6350ed4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b1b74dad6350ed4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b1b74dad6350ed4)]
    fn rust_2b1b74dad6350ed4(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b1b74dad6350ed4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b1b74dad6350ed4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B1B74DAD6350ED4,
        GROUP_NAME,
        "count_rust_x20_x7e_2b1b74dad6350ed4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b1b74dad6350ed4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b1b74dad6350ed4)]
    fn reference_2b1b74dad6350ed4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b1b74dad6350ed4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40679037b96c8b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40679037B96C8B25,
        GROUP_NAME,
        "count_rust_x00_x7f_z_40679037b96c8b25"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40679037b96c8b25)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40679037b96c8b25)]
    fn rust_40679037b96c8b25(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40679037b96c8b25"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40679037b96c8b25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40679037B96C8B25,
        GROUP_NAME,
        "count_rust_x00_x7f_z_40679037b96c8b25"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40679037b96c8b25)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40679037b96c8b25)]
    fn reference_40679037b96c8b25(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40679037b96c8b25"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50f24a3611e12048(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50F24A3611E12048,
        GROUP_NAME,
        "count_rust_a_x21_x7e_z_50f24a3611e12048"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50f24a3611e12048)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50f24a3611e12048)]
    fn rust_50f24a3611e12048(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50f24a3611e12048"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50f24a3611e12048(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50F24A3611E12048,
        GROUP_NAME,
        "count_rust_a_x21_x7e_z_50f24a3611e12048"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50f24a3611e12048)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50f24a3611e12048)]
    fn reference_50f24a3611e12048(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50f24a3611e12048"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5da92b0ca75966ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DA92B0CA75966EE,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_5da92b0ca75966ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5da92b0ca75966ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5da92b0ca75966ee)]
    fn native_5da92b0ca75966ee(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5da92b0ca75966ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5da92b0ca75966ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DA92B0CA75966EE,
        GROUP_NAME,
        "count_rust_0_9a_za_z_5da92b0ca75966ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5da92b0ca75966ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5da92b0ca75966ee)]
    fn rust_5da92b0ca75966ee(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5da92b0ca75966ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5da92b0ca75966ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DA92B0CA75966EE,
        GROUP_NAME,
        "count_rust_0_9a_za_z_5da92b0ca75966ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5da92b0ca75966ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5da92b0ca75966ee)]
    fn reference_5da92b0ca75966ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5da92b0ca75966ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80ccee5a14012d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80CCEE5A14012D05,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_80ccee5a14012d05"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::space_run(args = (8usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::alternating(args = (10usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80ccee5a14012d05)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80ccee5a14012d05)]
    fn native_80ccee5a14012d05(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80ccee5a14012d05"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_80ccee5a14012d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_80CCEE5A14012D05,
        GROUP_NAME,
        "count_rust_0_9a_za_z_80ccee5a14012d05"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::space_run(args = (8usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::alternating(args = (10usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_80ccee5a14012d05)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_80ccee5a14012d05)]
    fn rust_80ccee5a14012d05(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_80ccee5a14012d05"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_80ccee5a14012d05(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_80CCEE5A14012D05,
        GROUP_NAME,
        "count_rust_0_9a_za_z_80ccee5a14012d05"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_80ccee5a14012d05)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_80ccee5a14012d05)]
    fn reference_80ccee5a14012d05(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_80ccee5a14012d05"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ff5580186956f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8FF5580186956F8F, GROUP_NAME, "count_pcre_0_9_8ff5580186956f8f")]
    #[bench::empty(args = (0usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ff5580186956f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ff5580186956f8f)]
    fn native_8ff5580186956f8f(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ff5580186956f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8ff5580186956f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8FF5580186956F8F, GROUP_NAME, "count_rust_0_9_8ff5580186956f8f")]
    #[bench::empty(args = (0usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8ff5580186956f8f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8ff5580186956f8f)]
    fn rust_8ff5580186956f8f(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8ff5580186956f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8ff5580186956f8f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FF5580186956F8F,
        GROUP_NAME,
        "count_rust_0_9_8ff5580186956f8f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8ff5580186956f8f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8ff5580186956f8f)]
    fn reference_8ff5580186956f8f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8ff5580186956f8f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9de49b8a2baea28d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9DE49B8A2BAEA28D,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_9de49b8a2baea28d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::space_run(args = (8usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::alternating(args = (10usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9de49b8a2baea28d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9de49b8a2baea28d)]
    fn native_9de49b8a2baea28d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9de49b8a2baea28d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9de49b8a2baea28d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DE49B8A2BAEA28D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9de49b8a2baea28d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9de49b8a2baea28d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9de49b8a2baea28d)]
    fn rust_9de49b8a2baea28d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9de49b8a2baea28d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9de49b8a2baea28d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DE49B8A2BAEA28D,
        GROUP_NAME,
        "count_rust_a_za_z0_9_9de49b8a2baea28d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9de49b8a2baea28d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9de49b8a2baea28d)]
    fn reference_9de49b8a2baea28d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9de49b8a2baea28d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a9a4e5e8255b3be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A9A4E5E8255B3BE9,
        GROUP_NAME,
        "count_pcre_a_z0_9_a9a4e5e8255b3be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::space_run(args = (8usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::alternating(args = (10usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a9a4e5e8255b3be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a9a4e5e8255b3be9)]
    fn native_a9a4e5e8255b3be9(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a9a4e5e8255b3be9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9a4e5e8255b3be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9A4E5E8255B3BE9,
        GROUP_NAME,
        "count_rust_a_z0_9_a9a4e5e8255b3be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9a4e5e8255b3be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9a4e5e8255b3be9)]
    fn rust_a9a4e5e8255b3be9(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9a4e5e8255b3be9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9a4e5e8255b3be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9A4E5E8255B3BE9,
        GROUP_NAME,
        "count_rust_a_z0_9_a9a4e5e8255b3be9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9a4e5e8255b3be9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9a4e5e8255b3be9)]
    fn reference_a9a4e5e8255b3be9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9a4e5e8255b3be9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ab97f36af17050b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AB97F36AF17050B9,
        GROUP_NAME,
        "count_pcre_0_9a_f_ab97f36af17050b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ab97f36af17050b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ab97f36af17050b9)]
    fn native_ab97f36af17050b9(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ab97f36af17050b9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab97f36af17050b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB97F36AF17050B9,
        GROUP_NAME,
        "count_rust_0_9a_f_ab97f36af17050b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab97f36af17050b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab97f36af17050b9)]
    fn rust_ab97f36af17050b9(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab97f36af17050b9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab97f36af17050b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB97F36AF17050B9,
        GROUP_NAME,
        "count_rust_0_9a_f_ab97f36af17050b9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab97f36af17050b9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab97f36af17050b9)]
    fn reference_ab97f36af17050b9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab97f36af17050b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cbaaf63e21a30ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CBAAF63E21A30EA5,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_cbaaf63e21a30ea5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::space_run(args = (8usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::alternating(args = (10usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cbaaf63e21a30ea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cbaaf63e21a30ea5)]
    fn native_cbaaf63e21a30ea5(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cbaaf63e21a30ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cbaaf63e21a30ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CBAAF63E21A30EA5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cbaaf63e21a30ea5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cbaaf63e21a30ea5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cbaaf63e21a30ea5)]
    fn rust_cbaaf63e21a30ea5(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cbaaf63e21a30ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cbaaf63e21a30ea5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CBAAF63E21A30EA5,
        GROUP_NAME,
        "count_rust_a_za_z0_9_cbaaf63e21a30ea5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cbaaf63e21a30ea5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cbaaf63e21a30ea5)]
    fn reference_cbaaf63e21a30ea5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cbaaf63e21a30ea5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d234563bb1eea954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D234563BB1EEA954,
        GROUP_NAME,
        "count_rust_a_space_z_d234563bb1eea954"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d234563bb1eea954)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d234563bb1eea954)]
    fn rust_d234563bb1eea954(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d234563bb1eea954"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d234563bb1eea954(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D234563BB1EEA954,
        GROUP_NAME,
        "count_rust_a_space_z_d234563bb1eea954"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d234563bb1eea954)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d234563bb1eea954)]
    fn reference_d234563bb1eea954(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d234563bb1eea954"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d62f33cd9ac5c9b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D62F33CD9AC5C9B4,
        GROUP_NAME,
        "count_pcre_x20_x7e_d62f33cd9ac5c9b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d62f33cd9ac5c9b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d62f33cd9ac5c9b4)]
    fn native_d62f33cd9ac5c9b4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d62f33cd9ac5c9b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d62f33cd9ac5c9b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D62F33CD9AC5C9B4,
        GROUP_NAME,
        "count_rust_x20_x7e_d62f33cd9ac5c9b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d62f33cd9ac5c9b4)]
    fn rust_d62f33cd9ac5c9b4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d62f33cd9ac5c9b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d62f33cd9ac5c9b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D62F33CD9AC5C9B4,
        GROUP_NAME,
        "count_rust_x20_x7e_d62f33cd9ac5c9b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d62f33cd9ac5c9b4)]
    fn reference_d62f33cd9ac5c9b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d62f33cd9ac5c9b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d83f6ac7f58cb8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D83F6AC7F58CB8ED,
        GROUP_NAME,
        "count_pcre_0_9a_za_z_d83f6ac7f58cb8ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d83f6ac7f58cb8ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d83f6ac7f58cb8ed)]
    fn native_d83f6ac7f58cb8ed(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d83f6ac7f58cb8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d83f6ac7f58cb8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D83F6AC7F58CB8ED,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d83f6ac7f58cb8ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d83f6ac7f58cb8ed)]
    fn rust_d83f6ac7f58cb8ed(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d83f6ac7f58cb8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d83f6ac7f58cb8ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D83F6AC7F58CB8ED,
        GROUP_NAME,
        "count_rust_0_9a_za_z_d83f6ac7f58cb8ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d83f6ac7f58cb8ed)]
    fn reference_d83f6ac7f58cb8ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d83f6ac7f58cb8ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9cb625e7357e35c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9CB625E7357E35C,
        GROUP_NAME,
        "count_pcre_0_9_a_e_e9cb625e7357e35c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9cb625e7357e35c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9cb625e7357e35c)]
    fn native_e9cb625e7357e35c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9cb625e7357e35c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9cb625e7357e35c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9CB625E7357E35C,
        GROUP_NAME,
        "count_rust_0_9_a_e_e9cb625e7357e35c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9cb625e7357e35c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9cb625e7357e35c)]
    fn rust_e9cb625e7357e35c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9cb625e7357e35c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9cb625e7357e35c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9CB625E7357E35C,
        GROUP_NAME,
        "count_rust_0_9_a_e_e9cb625e7357e35c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9cb625e7357e35c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9cb625e7357e35c)]
    fn reference_e9cb625e7357e35c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9cb625e7357e35c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbc91aedf275c23a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBC91AEDF275C23A,
        GROUP_NAME,
        "count_pcre_x00_x08_x0b_x0c_fbc91aedf275c23a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbc91aedf275c23a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbc91aedf275c23a)]
    fn native_fbc91aedf275c23a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbc91aedf275c23a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fbc91aedf275c23a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FBC91AEDF275C23A,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_fbc91aedf275c23a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fbc91aedf275c23a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fbc91aedf275c23a)]
    fn rust_fbc91aedf275c23a(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fbc91aedf275c23a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fbc91aedf275c23a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FBC91AEDF275C23A,
        GROUP_NAME,
        "count_rust_x00_x08_x0b_x0c_fbc91aedf275c23a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fbc91aedf275c23a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fbc91aedf275c23a)]
    fn reference_fbc91aedf275c23a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fbc91aedf275c23a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe69f7ea227f6cf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE69F7EA227F6CF6,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_fe69f7ea227f6cf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe69f7ea227f6cf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe69f7ea227f6cf6)]
    fn native_fe69f7ea227f6cf6(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe69f7ea227f6cf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe69f7ea227f6cf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE69F7EA227F6CF6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fe69f7ea227f6cf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe69f7ea227f6cf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe69f7ea227f6cf6)]
    fn rust_fe69f7ea227f6cf6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe69f7ea227f6cf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe69f7ea227f6cf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE69F7EA227F6CF6,
        GROUP_NAME,
        "count_rust_a_za_z0_9_fe69f7ea227f6cf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe69f7ea227f6cf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe69f7ea227f6cf6)]
    fn reference_fe69f7ea227f6cf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe69f7ea227f6cf6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a0b291690cc8268e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A0B291690CC8268E,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_a0b291690cc8268e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a0b291690cc8268e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a0b291690cc8268e)]
    fn native_a0b291690cc8268e(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a0b291690cc8268e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a0b291690cc8268e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A0B291690CC8268E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a0b291690cc8268e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a0b291690cc8268e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a0b291690cc8268e)]
    fn rust_a0b291690cc8268e(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a0b291690cc8268e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a0b291690cc8268e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A0B291690CC8268E,
        GROUP_NAME,
        "count_rust_a_za_z0_9_a0b291690cc8268e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a0b291690cc8268e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a0b291690cc8268e)]
    fn reference_a0b291690cc8268e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a0b291690cc8268e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_28e7a3bcebc2d547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_28E7A3BCEBC2D547,
        GROUP_NAME,
        "count_rust_0_ffff_28e7a3bcebc2d547"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::space_run(args = (8usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::alternating(args = (10usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_28e7a3bcebc2d547)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_28e7a3bcebc2d547)]
    fn rust_28e7a3bcebc2d547(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_28e7a3bcebc2d547"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_28e7a3bcebc2d547(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_28E7A3BCEBC2D547,
        GROUP_NAME,
        "count_rust_0_ffff_28e7a3bcebc2d547"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_28e7a3bcebc2d547)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_28e7a3bcebc2d547)]
    fn reference_28e7a3bcebc2d547(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_28e7a3bcebc2d547"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_71d32bbd50e4e9d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_71D32BBD50E4E9D8,
        GROUP_NAME,
        "count_rust_a_z_url_71d32bbd50e4e9d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_71d32bbd50e4e9d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_71d32bbd50e4e9d8)]
    fn rust_71d32bbd50e4e9d8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_71d32bbd50e4e9d8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_71d32bbd50e4e9d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_71D32BBD50E4E9D8,
        GROUP_NAME,
        "count_rust_a_z_url_71d32bbd50e4e9d8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_71d32bbd50e4e9d8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_71d32bbd50e4e9d8)]
    fn reference_71d32bbd50e4e9d8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_71d32bbd50e4e9d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67f1cea36f4991f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67F1CEA36F4991F6,
        GROUP_NAME,
        "count_pcre_0_9_format_67f1cea36f4991f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67f1cea36f4991f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67f1cea36f4991f6)]
    fn native_67f1cea36f4991f6(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67f1cea36f4991f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_67f1cea36f4991f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_67F1CEA36F4991F6,
        GROUP_NAME,
        "count_rust_0_9_format_67f1cea36f4991f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_67f1cea36f4991f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_67f1cea36f4991f6)]
    fn rust_67f1cea36f4991f6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_67f1cea36f4991f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_67f1cea36f4991f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_67F1CEA36F4991F6,
        GROUP_NAME,
        "count_rust_0_9_format_67f1cea36f4991f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_67f1cea36f4991f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_67f1cea36f4991f6)]
    fn reference_67f1cea36f4991f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_67f1cea36f4991f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b12af1b3b7032ff3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B12AF1B3B7032FF3,
        GROUP_NAME,
        "count_pcre_a_z_0_9_b12af1b3b7032ff3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::space_run(args = (8usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::alternating(args = (10usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b12af1b3b7032ff3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b12af1b3b7032ff3)]
    fn native_b12af1b3b7032ff3(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b12af1b3b7032ff3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b12af1b3b7032ff3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B12AF1B3B7032FF3,
        GROUP_NAME,
        "count_rust_a_z_0_9_b12af1b3b7032ff3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b12af1b3b7032ff3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b12af1b3b7032ff3)]
    fn rust_b12af1b3b7032ff3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b12af1b3b7032ff3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b12af1b3b7032ff3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B12AF1B3B7032FF3,
        GROUP_NAME,
        "count_rust_a_z_0_9_b12af1b3b7032ff3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b12af1b3b7032ff3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b12af1b3b7032ff3)]
    fn reference_b12af1b3b7032ff3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b12af1b3b7032ff3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6cf0649880d0dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6CF0649880D0DC9,
        GROUP_NAME,
        "count_pcre_a_z0_9_php_d6cf0649880d0dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6cf0649880d0dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6cf0649880d0dc9)]
    fn native_d6cf0649880d0dc9(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6cf0649880d0dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6cf0649880d0dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6CF0649880D0DC9,
        GROUP_NAME,
        "count_rust_a_z0_9_php_d6cf0649880d0dc9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6cf0649880d0dc9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6cf0649880d0dc9)]
    fn rust_d6cf0649880d0dc9(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6cf0649880d0dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6cf0649880d0dc9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6CF0649880D0DC9,
        GROUP_NAME,
        "count_rust_a_z0_9_php_d6cf0649880d0dc9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6cf0649880d0dc9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6cf0649880d0dc9)]
    fn reference_d6cf0649880d0dc9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6cf0649880d0dc9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f8c5e1f9312fe4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7F8C5E1F9312FE4F, GROUP_NAME, "count_rust_a_a_z_7f8c5e1f9312fe4f")]
    #[bench::empty(args = (0usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f8c5e1f9312fe4f)]
    fn rust_7f8c5e1f9312fe4f(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f8c5e1f9312fe4f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f8c5e1f9312fe4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F8C5E1F9312FE4F,
        GROUP_NAME,
        "count_rust_a_a_z_7f8c5e1f9312fe4f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f8c5e1f9312fe4f)]
    fn reference_7f8c5e1f9312fe4f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f8c5e1f9312fe4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f73a6ff242190f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F73A6FF242190F7F,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_f73a6ff242190f7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f73a6ff242190f7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f73a6ff242190f7f)]
    fn native_f73a6ff242190f7f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f73a6ff242190f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f73a6ff242190f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F73A6FF242190F7F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f73a6ff242190f7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f73a6ff242190f7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f73a6ff242190f7f)]
    fn rust_f73a6ff242190f7f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f73a6ff242190f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f73a6ff242190f7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F73A6FF242190F7F,
        GROUP_NAME,
        "count_rust_a_za_z0_9_f73a6ff242190f7f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f73a6ff242190f7f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f73a6ff242190f7f)]
    fn reference_f73a6ff242190f7f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f73a6ff242190f7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e403e3724adfced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E403E3724ADFCED,
        GROUP_NAME,
        "count_pcre_0_9_0_13_5e403e3724adfced"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e403e3724adfced)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e403e3724adfced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e403e3724adfced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e403e3724adfced)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e403e3724adfced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e403e3724adfced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e403e3724adfced)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e403e3724adfced)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e403e3724adfced)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e403e3724adfced)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e403e3724adfced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e403e3724adfced)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e403e3724adfced)]
    fn native_5e403e3724adfced(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e403e3724adfced"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e403e3724adfced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E403E3724ADFCED,
        GROUP_NAME,
        "count_rust_0_9_0_13_5e403e3724adfced"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e403e3724adfced)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e403e3724adfced)]
    fn rust_5e403e3724adfced(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e403e3724adfced"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e403e3724adfced(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E403E3724ADFCED,
        GROUP_NAME,
        "count_rust_0_9_0_13_5e403e3724adfced"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e403e3724adfced)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e403e3724adfced)]
    fn reference_5e403e3724adfced(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e403e3724adfced"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6902e5372b5e8e0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6902E5372B5E8E0E,
        GROUP_NAME,
        "count_pcre_0_9_0_12_6902e5372b5e8e0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6902e5372b5e8e0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6902e5372b5e8e0e)]
    fn native_6902e5372b5e8e0e(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6902e5372b5e8e0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6902e5372b5e8e0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6902E5372B5E8E0E,
        GROUP_NAME,
        "count_rust_0_9_0_12_6902e5372b5e8e0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6902e5372b5e8e0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6902e5372b5e8e0e)]
    fn rust_6902e5372b5e8e0e(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6902e5372b5e8e0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6902e5372b5e8e0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6902E5372B5E8E0E,
        GROUP_NAME,
        "count_rust_0_9_0_12_6902e5372b5e8e0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6902e5372b5e8e0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6902e5372b5e8e0e)]
    fn reference_6902e5372b5e8e0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6902e5372b5e8e0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18d58f24a067fd79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_18D58F24A067FD79, GROUP_NAME, "count_pcre_0_9_18d58f24a067fd79")]
    #[bench::empty(args = (0usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::space_run(args = (8usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::alternating(args = (10usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18d58f24a067fd79)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18d58f24a067fd79)]
    fn native_18d58f24a067fd79(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18d58f24a067fd79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18d58f24a067fd79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_18D58F24A067FD79, GROUP_NAME, "count_rust_0_9_18d58f24a067fd79")]
    #[bench::empty(args = (0usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18d58f24a067fd79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18d58f24a067fd79)]
    fn rust_18d58f24a067fd79(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18d58f24a067fd79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18d58f24a067fd79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18D58F24A067FD79,
        GROUP_NAME,
        "count_rust_0_9_18d58f24a067fd79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18d58f24a067fd79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18d58f24a067fd79)]
    fn reference_18d58f24a067fd79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18d58f24a067fd79"
        );
        std::hint::black_box(result)
    }
    fn setup_native_81605ba201ad8917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_81605BA201AD8917,
        GROUP_NAME,
        "count_pcre_ee0_9_t_81605ba201ad8917"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_81605ba201ad8917)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_81605ba201ad8917)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_81605ba201ad8917)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_81605ba201ad8917)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_81605ba201ad8917)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_81605ba201ad8917)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_81605ba201ad8917)]
    #[bench::zero_run(args = (7usize), setup = setup_native_81605ba201ad8917)]
    #[bench::space_run(args = (8usize), setup = setup_native_81605ba201ad8917)]
    #[bench::newline_run(args = (9usize), setup = setup_native_81605ba201ad8917)]
    #[bench::alternating(args = (10usize), setup = setup_native_81605ba201ad8917)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_81605ba201ad8917)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_81605ba201ad8917)]
    fn native_81605ba201ad8917(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_81605ba201ad8917"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_81605ba201ad8917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_81605BA201AD8917,
        GROUP_NAME,
        "count_rust_ee0_9_t_81605ba201ad8917"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::space_run(args = (8usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::alternating(args = (10usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_81605ba201ad8917)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_81605ba201ad8917)]
    fn rust_81605ba201ad8917(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_81605ba201ad8917"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_81605ba201ad8917(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_81605BA201AD8917,
        GROUP_NAME,
        "count_rust_ee0_9_t_81605ba201ad8917"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_81605ba201ad8917)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_81605ba201ad8917)]
    fn reference_81605ba201ad8917(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_81605ba201ad8917"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad8ffab20bebcf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AD8FFAB20BEBCF21, GROUP_NAME, "count_pcre_0_9_ad8ffab20bebcf21")]
    #[bench::empty(args = (0usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad8ffab20bebcf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad8ffab20bebcf21)]
    fn native_ad8ffab20bebcf21(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad8ffab20bebcf21"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad8ffab20bebcf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AD8FFAB20BEBCF21, GROUP_NAME, "count_rust_0_9_ad8ffab20bebcf21")]
    #[bench::empty(args = (0usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad8ffab20bebcf21)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad8ffab20bebcf21)]
    fn rust_ad8ffab20bebcf21(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad8ffab20bebcf21"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad8ffab20bebcf21(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD8FFAB20BEBCF21,
        GROUP_NAME,
        "count_rust_0_9_ad8ffab20bebcf21"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad8ffab20bebcf21)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad8ffab20bebcf21)]
    fn reference_ad8ffab20bebcf21(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad8ffab20bebcf21"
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
                criterion::BenchmarkId::new(NATIVE_82D5A07C94784806.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_82d5a07c94784806(regime);
                    bencher.iter(|| native_82d5a07c94784806(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_82D5A07C94784806.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_82d5a07c94784806(regime);
                    bencher.iter(|| rust_82d5a07c94784806(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_82D5A07C94784806.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_82d5a07c94784806(regime);
                    bencher.iter(|| reference_82d5a07c94784806(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE145E3DF1FA194C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae145e3df1fa194c(regime);
                    bencher.iter(|| rust_ae145e3df1fa194c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE145E3DF1FA194C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae145e3df1fa194c(regime);
                    bencher.iter(|| reference_ae145e3df1fa194c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B0C04EE603B4E59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b0c04ee603b4e59(regime);
                    bencher.iter(|| native_1b0c04ee603b4e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B0C04EE603B4E59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b0c04ee603b4e59(regime);
                    bencher.iter(|| rust_1b0c04ee603b4e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B0C04EE603B4E59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b0c04ee603b4e59(regime);
                    bencher.iter(|| reference_1b0c04ee603b4e59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B1B74DAD6350ED4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b1b74dad6350ed4(regime);
                    bencher.iter(|| native_2b1b74dad6350ed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B1B74DAD6350ED4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b1b74dad6350ed4(regime);
                    bencher.iter(|| rust_2b1b74dad6350ed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B1B74DAD6350ED4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b1b74dad6350ed4(regime);
                    bencher.iter(|| reference_2b1b74dad6350ed4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40679037B96C8B25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40679037b96c8b25(regime);
                    bencher.iter(|| rust_40679037b96c8b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40679037B96C8B25.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40679037b96c8b25(regime);
                    bencher.iter(|| reference_40679037b96c8b25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50F24A3611E12048.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50f24a3611e12048(regime);
                    bencher.iter(|| rust_50f24a3611e12048(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50F24A3611E12048.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50f24a3611e12048(regime);
                    bencher.iter(|| reference_50f24a3611e12048(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DA92B0CA75966EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5da92b0ca75966ee(regime);
                    bencher.iter(|| native_5da92b0ca75966ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DA92B0CA75966EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5da92b0ca75966ee(regime);
                    bencher.iter(|| rust_5da92b0ca75966ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DA92B0CA75966EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5da92b0ca75966ee(regime);
                    bencher.iter(|| reference_5da92b0ca75966ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80CCEE5A14012D05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80ccee5a14012d05(regime);
                    bencher.iter(|| native_80ccee5a14012d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_80CCEE5A14012D05.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_80ccee5a14012d05(regime);
                    bencher.iter(|| rust_80ccee5a14012d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_80CCEE5A14012D05.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_80ccee5a14012d05(regime);
                    bencher.iter(|| reference_80ccee5a14012d05(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FF5580186956F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ff5580186956f8f(regime);
                    bencher.iter(|| native_8ff5580186956f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FF5580186956F8F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8ff5580186956f8f(regime);
                    bencher.iter(|| rust_8ff5580186956f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FF5580186956F8F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8ff5580186956f8f(regime);
                    bencher.iter(|| reference_8ff5580186956f8f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9DE49B8A2BAEA28D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9de49b8a2baea28d(regime);
                    bencher.iter(|| native_9de49b8a2baea28d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DE49B8A2BAEA28D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9de49b8a2baea28d(regime);
                    bencher.iter(|| rust_9de49b8a2baea28d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DE49B8A2BAEA28D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9de49b8a2baea28d(regime);
                    bencher.iter(|| reference_9de49b8a2baea28d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A9A4E5E8255B3BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a9a4e5e8255b3be9(regime);
                    bencher.iter(|| native_a9a4e5e8255b3be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9A4E5E8255B3BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9a4e5e8255b3be9(regime);
                    bencher.iter(|| rust_a9a4e5e8255b3be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9A4E5E8255B3BE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9a4e5e8255b3be9(regime);
                    bencher.iter(|| reference_a9a4e5e8255b3be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AB97F36AF17050B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ab97f36af17050b9(regime);
                    bencher.iter(|| native_ab97f36af17050b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB97F36AF17050B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab97f36af17050b9(regime);
                    bencher.iter(|| rust_ab97f36af17050b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB97F36AF17050B9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab97f36af17050b9(regime);
                    bencher.iter(|| reference_ab97f36af17050b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CBAAF63E21A30EA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cbaaf63e21a30ea5(regime);
                    bencher.iter(|| native_cbaaf63e21a30ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CBAAF63E21A30EA5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cbaaf63e21a30ea5(regime);
                    bencher.iter(|| rust_cbaaf63e21a30ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CBAAF63E21A30EA5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cbaaf63e21a30ea5(regime);
                    bencher.iter(|| reference_cbaaf63e21a30ea5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D234563BB1EEA954.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d234563bb1eea954(regime);
                    bencher.iter(|| rust_d234563bb1eea954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D234563BB1EEA954.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d234563bb1eea954(regime);
                    bencher.iter(|| reference_d234563bb1eea954(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D62F33CD9AC5C9B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d62f33cd9ac5c9b4(regime);
                    bencher.iter(|| native_d62f33cd9ac5c9b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D62F33CD9AC5C9B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d62f33cd9ac5c9b4(regime);
                    bencher.iter(|| rust_d62f33cd9ac5c9b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D62F33CD9AC5C9B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d62f33cd9ac5c9b4(regime);
                    bencher.iter(|| reference_d62f33cd9ac5c9b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D83F6AC7F58CB8ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d83f6ac7f58cb8ed(regime);
                    bencher.iter(|| native_d83f6ac7f58cb8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D83F6AC7F58CB8ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d83f6ac7f58cb8ed(regime);
                    bencher.iter(|| rust_d83f6ac7f58cb8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D83F6AC7F58CB8ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d83f6ac7f58cb8ed(regime);
                    bencher.iter(|| reference_d83f6ac7f58cb8ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9CB625E7357E35C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9cb625e7357e35c(regime);
                    bencher.iter(|| native_e9cb625e7357e35c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9CB625E7357E35C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9cb625e7357e35c(regime);
                    bencher.iter(|| rust_e9cb625e7357e35c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9CB625E7357E35C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9cb625e7357e35c(regime);
                    bencher.iter(|| reference_e9cb625e7357e35c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBC91AEDF275C23A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbc91aedf275c23a(regime);
                    bencher.iter(|| native_fbc91aedf275c23a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FBC91AEDF275C23A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fbc91aedf275c23a(regime);
                    bencher.iter(|| rust_fbc91aedf275c23a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FBC91AEDF275C23A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fbc91aedf275c23a(regime);
                    bencher.iter(|| reference_fbc91aedf275c23a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE69F7EA227F6CF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe69f7ea227f6cf6(regime);
                    bencher.iter(|| native_fe69f7ea227f6cf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE69F7EA227F6CF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe69f7ea227f6cf6(regime);
                    bencher.iter(|| rust_fe69f7ea227f6cf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE69F7EA227F6CF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe69f7ea227f6cf6(regime);
                    bencher.iter(|| reference_fe69f7ea227f6cf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A0B291690CC8268E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a0b291690cc8268e(regime);
                    bencher.iter(|| native_a0b291690cc8268e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A0B291690CC8268E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a0b291690cc8268e(regime);
                    bencher.iter(|| rust_a0b291690cc8268e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A0B291690CC8268E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a0b291690cc8268e(regime);
                    bencher.iter(|| reference_a0b291690cc8268e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_28E7A3BCEBC2D547.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_28e7a3bcebc2d547(regime);
                    bencher.iter(|| rust_28e7a3bcebc2d547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_28E7A3BCEBC2D547.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_28e7a3bcebc2d547(regime);
                    bencher.iter(|| reference_28e7a3bcebc2d547(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_71D32BBD50E4E9D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_71d32bbd50e4e9d8(regime);
                    bencher.iter(|| rust_71d32bbd50e4e9d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_71D32BBD50E4E9D8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_71d32bbd50e4e9d8(regime);
                    bencher.iter(|| reference_71d32bbd50e4e9d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67F1CEA36F4991F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67f1cea36f4991f6(regime);
                    bencher.iter(|| native_67f1cea36f4991f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_67F1CEA36F4991F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_67f1cea36f4991f6(regime);
                    bencher.iter(|| rust_67f1cea36f4991f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_67F1CEA36F4991F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_67f1cea36f4991f6(regime);
                    bencher.iter(|| reference_67f1cea36f4991f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B12AF1B3B7032FF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b12af1b3b7032ff3(regime);
                    bencher.iter(|| native_b12af1b3b7032ff3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B12AF1B3B7032FF3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b12af1b3b7032ff3(regime);
                    bencher.iter(|| rust_b12af1b3b7032ff3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B12AF1B3B7032FF3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b12af1b3b7032ff3(regime);
                    bencher.iter(|| reference_b12af1b3b7032ff3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6CF0649880D0DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6cf0649880d0dc9(regime);
                    bencher.iter(|| native_d6cf0649880d0dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6CF0649880D0DC9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6cf0649880d0dc9(regime);
                    bencher.iter(|| rust_d6cf0649880d0dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6CF0649880D0DC9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6cf0649880d0dc9(regime);
                    bencher.iter(|| reference_d6cf0649880d0dc9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F8C5E1F9312FE4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f8c5e1f9312fe4f(regime);
                    bencher.iter(|| rust_7f8c5e1f9312fe4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F8C5E1F9312FE4F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f8c5e1f9312fe4f(regime);
                    bencher.iter(|| reference_7f8c5e1f9312fe4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F73A6FF242190F7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f73a6ff242190f7f(regime);
                    bencher.iter(|| native_f73a6ff242190f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F73A6FF242190F7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f73a6ff242190f7f(regime);
                    bencher.iter(|| rust_f73a6ff242190f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F73A6FF242190F7F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f73a6ff242190f7f(regime);
                    bencher.iter(|| reference_f73a6ff242190f7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E403E3724ADFCED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e403e3724adfced(regime);
                    bencher.iter(|| native_5e403e3724adfced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E403E3724ADFCED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e403e3724adfced(regime);
                    bencher.iter(|| rust_5e403e3724adfced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E403E3724ADFCED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e403e3724adfced(regime);
                    bencher.iter(|| reference_5e403e3724adfced(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6902E5372B5E8E0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6902e5372b5e8e0e(regime);
                    bencher.iter(|| native_6902e5372b5e8e0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6902E5372B5E8E0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6902e5372b5e8e0e(regime);
                    bencher.iter(|| rust_6902e5372b5e8e0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6902E5372B5E8E0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6902e5372b5e8e0e(regime);
                    bencher.iter(|| reference_6902e5372b5e8e0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18D58F24A067FD79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18d58f24a067fd79(regime);
                    bencher.iter(|| native_18d58f24a067fd79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18D58F24A067FD79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18d58f24a067fd79(regime);
                    bencher.iter(|| rust_18d58f24a067fd79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18D58F24A067FD79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18d58f24a067fd79(regime);
                    bencher.iter(|| reference_18d58f24a067fd79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_81605BA201AD8917.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_81605ba201ad8917(regime);
                    bencher.iter(|| native_81605ba201ad8917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_81605BA201AD8917.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_81605ba201ad8917(regime);
                    bencher.iter(|| rust_81605ba201ad8917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_81605BA201AD8917.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_81605ba201ad8917(regime);
                    bencher.iter(|| reference_81605ba201ad8917(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD8FFAB20BEBCF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad8ffab20bebcf21(regime);
                    bencher.iter(|| native_ad8ffab20bebcf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD8FFAB20BEBCF21.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad8ffab20bebcf21(regime);
                    bencher.iter(|| rust_ad8ffab20bebcf21(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD8FFAB20BEBCF21.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad8ffab20bebcf21(regime);
                    bencher.iter(|| reference_ad8ffab20bebcf21(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_82D5A07C94784806 , RUST_82D5A07C94784806 , REFERENCE_82D5A07C94784806 , RUST_AE145E3DF1FA194C , REFERENCE_AE145E3DF1FA194C , NATIVE_1B0C04EE603B4E59 , RUST_1B0C04EE603B4E59 , REFERENCE_1B0C04EE603B4E59 , NATIVE_2B1B74DAD6350ED4 , RUST_2B1B74DAD6350ED4 , REFERENCE_2B1B74DAD6350ED4 , RUST_40679037B96C8B25 , REFERENCE_40679037B96C8B25 , RUST_50F24A3611E12048 , REFERENCE_50F24A3611E12048 , NATIVE_5DA92B0CA75966EE , RUST_5DA92B0CA75966EE , REFERENCE_5DA92B0CA75966EE , NATIVE_80CCEE5A14012D05 , RUST_80CCEE5A14012D05 , REFERENCE_80CCEE5A14012D05 , NATIVE_8FF5580186956F8F , RUST_8FF5580186956F8F , REFERENCE_8FF5580186956F8F , NATIVE_9DE49B8A2BAEA28D , RUST_9DE49B8A2BAEA28D , REFERENCE_9DE49B8A2BAEA28D , NATIVE_A9A4E5E8255B3BE9 , RUST_A9A4E5E8255B3BE9 , REFERENCE_A9A4E5E8255B3BE9 , NATIVE_AB97F36AF17050B9 , RUST_AB97F36AF17050B9 , REFERENCE_AB97F36AF17050B9 , NATIVE_CBAAF63E21A30EA5 , RUST_CBAAF63E21A30EA5 , REFERENCE_CBAAF63E21A30EA5 , RUST_D234563BB1EEA954 , REFERENCE_D234563BB1EEA954 , NATIVE_D62F33CD9AC5C9B4 , RUST_D62F33CD9AC5C9B4 , REFERENCE_D62F33CD9AC5C9B4 , NATIVE_D83F6AC7F58CB8ED , RUST_D83F6AC7F58CB8ED , REFERENCE_D83F6AC7F58CB8ED , NATIVE_E9CB625E7357E35C , RUST_E9CB625E7357E35C , REFERENCE_E9CB625E7357E35C , NATIVE_FBC91AEDF275C23A , RUST_FBC91AEDF275C23A , REFERENCE_FBC91AEDF275C23A , NATIVE_FE69F7EA227F6CF6 , RUST_FE69F7EA227F6CF6 , REFERENCE_FE69F7EA227F6CF6 , NATIVE_A0B291690CC8268E , RUST_A0B291690CC8268E , REFERENCE_A0B291690CC8268E , RUST_28E7A3BCEBC2D547 , REFERENCE_28E7A3BCEBC2D547 , RUST_71D32BBD50E4E9D8 , REFERENCE_71D32BBD50E4E9D8 , NATIVE_67F1CEA36F4991F6 , RUST_67F1CEA36F4991F6 , REFERENCE_67F1CEA36F4991F6 , NATIVE_B12AF1B3B7032FF3 , RUST_B12AF1B3B7032FF3 , REFERENCE_B12AF1B3B7032FF3 , NATIVE_D6CF0649880D0DC9 , RUST_D6CF0649880D0DC9 , REFERENCE_D6CF0649880D0DC9 , RUST_7F8C5E1F9312FE4F , REFERENCE_7F8C5E1F9312FE4F , NATIVE_F73A6FF242190F7F , RUST_F73A6FF242190F7F , REFERENCE_F73A6FF242190F7F , NATIVE_5E403E3724ADFCED , RUST_5E403E3724ADFCED , REFERENCE_5E403E3724ADFCED , NATIVE_6902E5372B5E8E0E , RUST_6902E5372B5E8E0E , REFERENCE_6902E5372B5E8E0E , NATIVE_18D58F24A067FD79 , RUST_18D58F24A067FD79 , REFERENCE_18D58F24A067FD79 , NATIVE_81605BA201AD8917 , RUST_81605BA201AD8917 , REFERENCE_81605BA201AD8917 , NATIVE_AD8FFAB20BEBCF21 , RUST_AD8FFAB20BEBCF21 , REFERENCE_AD8FFAB20BEBCF21] , } , } ,);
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
