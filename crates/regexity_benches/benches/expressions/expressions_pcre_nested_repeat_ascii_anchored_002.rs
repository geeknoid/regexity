//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_ascii_anchored_002";
regexity::regex!(Native0, "^[-]?[0-9]{1,10}(\\.[0-9]{1,9})?$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^[-]?[0-9]{1,10}(\\.[0-9]{1,9})?$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^0x[0-9a-f]++$", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^0x[0-9a-f]++$", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "\\AGHSA(-[23456789cfghjmpqrvwx]{4}){3}\\z",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "\\AGHSA(-[23456789cfghjmpqrvwx]{4}){3}\\z",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^#([A-Fa-f0-9]{3}){1,2}$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^#([A-Fa-f0-9]{3}){1,2}$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^#[0-9A-Fa-f]{3}([0-9A-Fa-f]{3})?$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^#[0-9A-Fa-f]{3}([0-9A-Fa-f]{3})?$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^%(?P<argnum>[0-9]*\\$)?(?P<width>[0-9]*)\\.?[0-9]*(?P<specifier>[sbdeEfFgGhHouxX])$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^%(?P<argnum>[0-9]*\\$)?(?P<width>[0-9]*)\\.?[0-9]*(?P<specifier>[sbdeEfFgGhHouxX])$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "^current_timestamp(\\([0-6]?\\))?$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^current_timestamp(\\([0-6]?\\))?$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^bedrock(-runtime)?(-fips)?\\.[a-z]{2}(?:-[a-z0-9]+)+-[0-9]+\\.amazonaws\\.com$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^bedrock(-runtime)?(-fips)?\\.[a-z]{2}(?:-[a-z0-9]+)+-[0-9]+\\.amazonaws\\.com$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^current_timestamp(?:\\(([0-9]*)\\))?$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^current_timestamp(?:\\(([0-9]*)\\))?$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^http[s]?:\\/\\/([a-z0-9-]+\\.)?db-ip\\.com",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^http[s]?:\\/\\/([a-z0-9-]+\\.)?db-ip\\.com",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^http[s]?:\\/\\/([a-z0-9-]+\\.)?db-ip\\.com\\/account\\/[0-9a-z]+\\/db",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^http[s]?:\\/\\/([a-z0-9-]+\\.)?db-ip\\.com\\/account\\/[0-9a-z]+\\/db",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^#(?:(?:[0-9a-f]{3}){1,2}|(?:[0-9a-f]{4}){1,2})$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^#(?:(?:[0-9a-f]{3}){1,2}|(?:[0-9a-f]{4}){1,2})$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\A(?::|(?:[a-f0-9]{1,4}:)+):(?:(?:[a-f0-9]{1,4}:)*[a-f0-9]{1,4})?\\z",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\A(?::|(?:[a-f0-9]{1,4}:)+):(?:(?:[a-f0-9]{1,4}:)*[a-f0-9]{1,4})?\\z",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\b((0(x|X)[0-9a-fA-F]([0-9a-fA-F']*[0-9a-fA-F])?)|(0(b|B)[01]([01']*[01])?)|(([0-9]([0-9']*[0-9])?\\.?[0-9]*([0-9']*[0-9])?)|(\\.[0-9]([0-9']*[0-9])?))((e|E)(\\+|-)?[0-9]([0-9']*[0-9])?)?)(L|l|UL|ul|u|U|F|f|ll|LL|ull|ULL)?\\b",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\b((0(x|X)[0-9a-fA-F]([0-9a-fA-F']*[0-9a-fA-F])?)|(0(b|B)[01]([01']*[01])?)|(([0-9]([0-9']*[0-9])?\\.?[0-9]*([0-9']*[0-9])?)|(\\.[0-9]([0-9']*[0-9])?))((e|E)(\\+|-)?[0-9]([0-9']*[0-9])?)?)(L|l|UL|ul|u|U|F|f|ll|LL|ull|ULL)?\\b",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "\\b[A-Z][a-zA-Z0-9_']*(\\.[A-Z][a-zA-Z0-9_']*)*\\b",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "\\b[A-Z][a-zA-Z0-9_']*(\\.[A-Z][a-zA-Z0-9_']*)*\\b",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "\\b[0-9a-fA-F]+(?:-[0-9a-fA-F]+){4}\\b",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "\\b[0-9a-fA-F]+(?:-[0-9a-fA-F]+){4}\\b",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "\\b[0-9]+\\.([0-9]*)?([eE][+-]?[0-9]+)?\\b",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "\\b[0-9]+\\.([0-9]*)?([eE][+-]?[0-9]+)?\\b",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\b-?[0-9]+(\\.[0-9])?(e[+-]?[0-9]+)?\\b",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\b-?[0-9]+(\\.[0-9])?(e[+-]?[0-9]+)?\\b",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\b-?0x[0-9A-Fa-f]+(\\.[0-9A-Fa-f]+)?(p[+-]?[0-9]+)?\\b\\b",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\b-?0x[0-9A-Fa-f]+(\\.[0-9A-Fa-f]+)?(p[+-]?[0-9]+)?\\b\\b",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\b(?:ba|t?c|k|z)?sh\\b", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\b(?:ba|t?c|k|z)?sh\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(\\.[a-z]{2,4})+$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(\\.[a-z]{2,4})+$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "((\\A|\\.)[0-9a-f]{4}){3}\\z", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "((\\A|\\.)[0-9a-f]{4}){3}\\z", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "/(comments/?)?(feed|rss2?|rdf|atom)(/+|$)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "/(comments/?)?(feed|rss2?|rdf|atom)(/+|$)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "/(comments/?)?(feed|rss2?|rdf|atom)(/+)?$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "/(comments/?)?(feed|rss2?|rdf|atom)(/+)?$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "(?:^|,)([a-z]{2,3})(?:[-][a-z]{4})?([-][a-z]{2})?",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "(?:^|,)([a-z]{2,3})(?:[-][a-z]{4})?([-][a-z]{2})?",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
static ENTRIES: [support::Entry; 25usize] = [
    support::Entry {
        local: 0usize,
        index: 11000usize,
        id: "fcad26051aababa7",
        pattern: "^[-]?[0-9]{1,10}(\\.[0-9]{1,9})?$",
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
        index: 10508usize,
        id: "52d0aad16d2f43ab",
        pattern: "^0x[0-9a-f]++$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Config/Util/XmlUtils.php",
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
        index: 7078usize,
        id: "e3ff394c0c359d85",
        pattern: "\\AGHSA(-[23456789cfghjmpqrvwx]{4}){3}\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 8677usize,
        id: "316d4f0a3d3fadc5",
        pattern: "^#([A-Fa-f0-9]{3}){1,2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 8689usize,
        id: "f6ba10fa3ba7de5c",
        pattern: "^#[0-9A-Fa-f]{3}([0-9A-Fa-f]{3})?$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/View/Elements/dashboard/Widgets/Index.ctp",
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
        index: 8707usize,
        id: "aadbec62e9bc749d",
        pattern: "^%(?P<argnum>[0-9]*\\$)?(?P<width>[0-9]*)\\.?[0-9]*(?P<specifier>[sbdeEfFgGhHouxX])$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Type/Php/SprintfFunctionDynamicReturnTypeExtension.php",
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
        index: 12433usize,
        id: "e9de083cb1ecc164",
        pattern: "^current_timestamp(\\([0-6]?\\))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Util.php",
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
        index: 12396usize,
        id: "c15579123f5409bc",
        pattern: "^bedrock(-runtime)?(-fips)?\\.[a-z]{2}(?:-[a-z0-9]+)+-[0-9]+\\.amazonaws\\.com$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/AIProviders/Provider/Bedrock.php",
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
        index: 12432usize,
        id: "7a8e2932f2f85ac0",
        pattern: "^current_timestamp(?:\\(([0-9]*)\\))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/mysql/Schema.php",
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
        index: 12597usize,
        id: "f22c5a5d4a7388ea",
        pattern: "^http[s]?:\\/\\/([a-z0-9-]+\\.)?db-ip\\.com",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/GeoIp2/GeoIP2AutoUpdater.php",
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
        index: 12598usize,
        id: "8fc597fc743ee66d",
        pattern: "^http[s]?:\\/\\/([a-z0-9-]+\\.)?db-ip\\.com\\/account\\/[0-9a-z]+\\/db",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/GeoIp2/GeoIP2AutoUpdater.php",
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
        index: 8670usize,
        id: "6a33e170dde2c1af",
        pattern: "^#(?:(?:[0-9a-f]{3}){1,2}|(?:[0-9a-f]{4}){1,2})$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 6992usize,
        id: "6947fb9409e249df",
        pattern: "\\A(?::|(?:[a-f0-9]{1,4}:)+):(?:(?:[a-f0-9]{1,4}:)*[a-f0-9]{1,4})?\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laminas/laminas-validator/blob/2642e9c0d4d6bee64e87370992ddabe89ea131d7/src/Ip.php",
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
        index: 7567usize,
        id: "3a002cfe610b6b52",
        pattern: "\\b((0(x|X)[0-9a-fA-F]([0-9a-fA-F']*[0-9a-fA-F])?)|(0(b|B)[01]([01']*[01])?)|(([0-9]([0-9']*[0-9])?\\.?[0-9]*([0-9']*[0-9])?)|(\\.[0-9]([0-9']*[0-9])?))((e|E)(\\+|-)?[0-9]([0-9']*[0-9])?)?)(L|l|UL|ul|u|U|F|f|ll|LL|ull|ULL)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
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
        index: 7825usize,
        id: "f3a5a436710c5e66",
        pattern: "\\b[A-Z][a-zA-Z0-9_']*(\\.[A-Z][a-zA-Z0-9_']*)*\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 7821usize,
        id: "19dfa1bee8021986",
        pattern: "\\b[0-9a-fA-F]+(?:-[0-9a-fA-F]+){4}\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/MinecraftCommands/syntax-mcfunction/blob/cb179b5cad5d5add8557f32bc77f2a714f409879/mcfunction.tmLanguage.json",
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
        index: 7820usize,
        id: "9056cf9e5669d686",
        pattern: "\\b[0-9]+\\.([0-9]*)?([eE][+-]?[0-9]+)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/INRIA/zelus/blob/5f6e4903103e136f52cdcefc13a9bdcff0f53abd/tools/zelus.tmLanguage.json",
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
        index: 7753usize,
        id: "2aa1307cf2b53bc3",
        pattern: "\\b-?[0-9]+(\\.[0-9])?(e[+-]?[0-9]+)?\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7752usize,
        id: "7f42ec184417c60f",
        pattern: "\\b-?0x[0-9A-Fa-f]+(\\.[0-9A-Fa-f]+)?(p[+-]?[0-9]+)?\\b\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/fastly/vscode-fastly-vcl/blob/01f09f5392d82d3544fe33e086d5fd718083d4c6/syntaxes/vcl.tmLanguage.json",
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
        index: 7604usize,
        id: "3335ebd918d37835",
        pattern: "\\b(?:ba|t?c|k|z)?sh\\b",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/garage/ack-1.96",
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
        index: 2626usize,
        id: "fa6d33e45645c405",
        pattern: "(\\.[a-z]{2,4})+$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 593usize,
        id: "d453cc0148b8fc5f",
        pattern: "((\\A|\\.)[0-9a-f]{4}){3}\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 3580usize,
        id: "e6a3be7121f84780",
        pattern: "/(comments/?)?(feed|rss2?|rdf|atom)(/+|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/canonical.php",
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
        index: 3579usize,
        id: "708b5e729226c823",
        pattern: "/(comments/?)?(feed|rss2?|rdf|atom)(/+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/canonical.php",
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
        index: 1035usize,
        id: "f5b243ca5b6f02fa",
        pattern: "(?:^|,)([a-z]{2,3})(?:[-][a-z]{4})?([-][a-z]{2})?",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Common.php",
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
];
mod measurements {
    use super::*;
    fn setup_native_fcad26051aababa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCAD26051AABABA7,
        GROUP_NAME,
        "count_pcre_0_9_1_10_fcad26051aababa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcad26051aababa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcad26051aababa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcad26051aababa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcad26051aababa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcad26051aababa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcad26051aababa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcad26051aababa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcad26051aababa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcad26051aababa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcad26051aababa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcad26051aababa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcad26051aababa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcad26051aababa7)]
    fn native_fcad26051aababa7(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcad26051aababa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcad26051aababa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCAD26051AABABA7,
        GROUP_NAME,
        "count_rust_0_9_1_10_fcad26051aababa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcad26051aababa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcad26051aababa7)]
    fn rust_fcad26051aababa7(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcad26051aababa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcad26051aababa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCAD26051AABABA7,
        GROUP_NAME,
        "count_rust_0_9_1_10_fcad26051aababa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcad26051aababa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcad26051aababa7)]
    fn reference_fcad26051aababa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcad26051aababa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_52d0aad16d2f43ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_52D0AAD16D2F43AB,
        GROUP_NAME,
        "count_pcre_0x_0_9a_f_52d0aad16d2f43ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_52d0aad16d2f43ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_52d0aad16d2f43ab)]
    fn native_52d0aad16d2f43ab(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_52d0aad16d2f43ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52d0aad16d2f43ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52D0AAD16D2F43AB,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_52d0aad16d2f43ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52d0aad16d2f43ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52d0aad16d2f43ab)]
    fn rust_52d0aad16d2f43ab(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52d0aad16d2f43ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52d0aad16d2f43ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52D0AAD16D2F43AB,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_52d0aad16d2f43ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52d0aad16d2f43ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52d0aad16d2f43ab)]
    fn reference_52d0aad16d2f43ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52d0aad16d2f43ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3ff394c0c359d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3FF394C0C359D85,
        GROUP_NAME,
        "count_rust_aghsa_23456789cfghjmpqrvwx_4_e3ff394c0c359d85"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3ff394c0c359d85)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3ff394c0c359d85)]
    fn rust_e3ff394c0c359d85(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3ff394c0c359d85"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3ff394c0c359d85(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3FF394C0C359D85,
        GROUP_NAME,
        "count_rust_aghsa_23456789cfghjmpqrvwx_4_e3ff394c0c359d85"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3ff394c0c359d85)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3ff394c0c359d85)]
    fn reference_e3ff394c0c359d85(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3ff394c0c359d85"
        );
        std::hint::black_box(result)
    }
    fn setup_native_316d4f0a3d3fadc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_316D4F0A3D3FADC5,
        GROUP_NAME,
        "count_pcre_a_fa_f0_9_316d4f0a3d3fadc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::space_run(args = (8usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::alternating(args = (10usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_316d4f0a3d3fadc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_316d4f0a3d3fadc5)]
    fn native_316d4f0a3d3fadc5(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_316d4f0a3d3fadc5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_316d4f0a3d3fadc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_316D4F0A3D3FADC5,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_316d4f0a3d3fadc5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_316d4f0a3d3fadc5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_316d4f0a3d3fadc5)]
    fn rust_316d4f0a3d3fadc5(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_316d4f0a3d3fadc5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_316d4f0a3d3fadc5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_316D4F0A3D3FADC5,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_316d4f0a3d3fadc5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_316d4f0a3d3fadc5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_316d4f0a3d3fadc5)]
    fn reference_316d4f0a3d3fadc5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_316d4f0a3d3fadc5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6ba10fa3ba7de5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6BA10FA3BA7DE5C,
        GROUP_NAME,
        "count_pcre_0_9a_fa_f_f6ba10fa3ba7de5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6ba10fa3ba7de5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6ba10fa3ba7de5c)]
    fn native_f6ba10fa3ba7de5c(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6ba10fa3ba7de5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f6ba10fa3ba7de5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F6BA10FA3BA7DE5C,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f6ba10fa3ba7de5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f6ba10fa3ba7de5c)]
    fn rust_f6ba10fa3ba7de5c(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f6ba10fa3ba7de5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f6ba10fa3ba7de5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F6BA10FA3BA7DE5C,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f6ba10fa3ba7de5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f6ba10fa3ba7de5c)]
    fn reference_f6ba10fa3ba7de5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f6ba10fa3ba7de5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aadbec62e9bc749d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AADBEC62E9BC749D,
        GROUP_NAME,
        "count_pcre_p_argnum_0_9_aadbec62e9bc749d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::space_run(args = (8usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::alternating(args = (10usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aadbec62e9bc749d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aadbec62e9bc749d)]
    fn native_aadbec62e9bc749d(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aadbec62e9bc749d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aadbec62e9bc749d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AADBEC62E9BC749D,
        GROUP_NAME,
        "count_rust_p_argnum_0_9_aadbec62e9bc749d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aadbec62e9bc749d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aadbec62e9bc749d)]
    fn rust_aadbec62e9bc749d(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aadbec62e9bc749d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aadbec62e9bc749d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AADBEC62E9BC749D,
        GROUP_NAME,
        "count_rust_p_argnum_0_9_aadbec62e9bc749d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aadbec62e9bc749d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aadbec62e9bc749d)]
    fn reference_aadbec62e9bc749d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aadbec62e9bc749d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e9de083cb1ecc164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E9DE083CB1ECC164,
        GROUP_NAME,
        "count_pcre_current_timestamp_0_6_e9de083cb1ecc164"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::space_run(args = (8usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::alternating(args = (10usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e9de083cb1ecc164)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e9de083cb1ecc164)]
    fn native_e9de083cb1ecc164(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e9de083cb1ecc164"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e9de083cb1ecc164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E9DE083CB1ECC164,
        GROUP_NAME,
        "count_rust_current_timestamp_0_6_e9de083cb1ecc164"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e9de083cb1ecc164)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e9de083cb1ecc164)]
    fn rust_e9de083cb1ecc164(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e9de083cb1ecc164"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e9de083cb1ecc164(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E9DE083CB1ECC164,
        GROUP_NAME,
        "count_rust_current_timestamp_0_6_e9de083cb1ecc164"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e9de083cb1ecc164)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e9de083cb1ecc164)]
    fn reference_e9de083cb1ecc164(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e9de083cb1ecc164"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c15579123f5409bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C15579123F5409BC,
        GROUP_NAME,
        "count_pcre_bedrock_runtime_fips_a_c15579123f5409bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c15579123f5409bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c15579123f5409bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c15579123f5409bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c15579123f5409bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c15579123f5409bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c15579123f5409bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c15579123f5409bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c15579123f5409bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_c15579123f5409bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c15579123f5409bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_c15579123f5409bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c15579123f5409bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c15579123f5409bc)]
    fn native_c15579123f5409bc(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c15579123f5409bc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c15579123f5409bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C15579123F5409BC,
        GROUP_NAME,
        "count_rust_bedrock_runtime_fips_a_c15579123f5409bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c15579123f5409bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c15579123f5409bc)]
    fn rust_c15579123f5409bc(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c15579123f5409bc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c15579123f5409bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C15579123F5409BC,
        GROUP_NAME,
        "count_rust_bedrock_runtime_fips_a_c15579123f5409bc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c15579123f5409bc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c15579123f5409bc)]
    fn reference_c15579123f5409bc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c15579123f5409bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a8e2932f2f85ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A8E2932F2F85AC0,
        GROUP_NAME,
        "count_pcre_current_timestamp_0_9_7a8e2932f2f85ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a8e2932f2f85ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a8e2932f2f85ac0)]
    fn native_7a8e2932f2f85ac0(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a8e2932f2f85ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7a8e2932f2f85ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7A8E2932F2F85AC0,
        GROUP_NAME,
        "count_rust_current_timestamp_0_9_7a8e2932f2f85ac0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7a8e2932f2f85ac0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7a8e2932f2f85ac0)]
    fn rust_7a8e2932f2f85ac0(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7a8e2932f2f85ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7a8e2932f2f85ac0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7A8E2932F2F85AC0,
        GROUP_NAME,
        "count_rust_current_timestamp_0_9_7a8e2932f2f85ac0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7a8e2932f2f85ac0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7a8e2932f2f85ac0)]
    fn reference_7a8e2932f2f85ac0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7a8e2932f2f85ac0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f22c5a5d4a7388ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F22C5A5D4A7388EA,
        GROUP_NAME,
        "count_pcre_http_s_a_z0_f22c5a5d4a7388ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::space_run(args = (8usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::alternating(args = (10usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f22c5a5d4a7388ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f22c5a5d4a7388ea)]
    fn native_f22c5a5d4a7388ea(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f22c5a5d4a7388ea"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f22c5a5d4a7388ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F22C5A5D4A7388EA,
        GROUP_NAME,
        "count_rust_http_s_a_z0_f22c5a5d4a7388ea"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f22c5a5d4a7388ea)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f22c5a5d4a7388ea)]
    fn rust_f22c5a5d4a7388ea(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f22c5a5d4a7388ea"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f22c5a5d4a7388ea(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F22C5A5D4A7388EA,
        GROUP_NAME,
        "count_rust_http_s_a_z0_f22c5a5d4a7388ea"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f22c5a5d4a7388ea)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f22c5a5d4a7388ea)]
    fn reference_f22c5a5d4a7388ea(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f22c5a5d4a7388ea"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8fc597fc743ee66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8FC597FC743EE66D,
        GROUP_NAME,
        "count_pcre_http_s_a_z0_8fc597fc743ee66d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::space_run(args = (8usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::alternating(args = (10usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8fc597fc743ee66d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8fc597fc743ee66d)]
    fn native_8fc597fc743ee66d(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8fc597fc743ee66d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8fc597fc743ee66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8FC597FC743EE66D,
        GROUP_NAME,
        "count_rust_http_s_a_z0_8fc597fc743ee66d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8fc597fc743ee66d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8fc597fc743ee66d)]
    fn rust_8fc597fc743ee66d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8fc597fc743ee66d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8fc597fc743ee66d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8FC597FC743EE66D,
        GROUP_NAME,
        "count_rust_http_s_a_z0_8fc597fc743ee66d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8fc597fc743ee66d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8fc597fc743ee66d)]
    fn reference_8fc597fc743ee66d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8fc597fc743ee66d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6a33e170dde2c1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6A33E170DDE2C1AF,
        GROUP_NAME,
        "count_pcre_0_9a_f_3_6a33e170dde2c1af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a33e170dde2c1af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a33e170dde2c1af)]
    fn native_6a33e170dde2c1af(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a33e170dde2c1af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a33e170dde2c1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A33E170DDE2C1AF,
        GROUP_NAME,
        "count_rust_0_9a_f_3_6a33e170dde2c1af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a33e170dde2c1af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a33e170dde2c1af)]
    fn rust_6a33e170dde2c1af(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a33e170dde2c1af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a33e170dde2c1af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A33E170DDE2C1AF,
        GROUP_NAME,
        "count_rust_0_9a_f_3_6a33e170dde2c1af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a33e170dde2c1af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a33e170dde2c1af)]
    fn reference_6a33e170dde2c1af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a33e170dde2c1af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6947fb9409e249df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6947FB9409E249DF,
        GROUP_NAME,
        "count_rust_a_a_f0_9_6947fb9409e249df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6947fb9409e249df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6947fb9409e249df)]
    fn rust_6947fb9409e249df(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6947fb9409e249df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6947fb9409e249df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6947FB9409E249DF,
        GROUP_NAME,
        "count_rust_a_a_f0_9_6947fb9409e249df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6947fb9409e249df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6947fb9409e249df)]
    fn reference_6947fb9409e249df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6947fb9409e249df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a002cfe610b6b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A002CFE610B6B52,
        GROUP_NAME,
        "count_pcre_b_0_x_x_3a002cfe610b6b52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a002cfe610b6b52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a002cfe610b6b52)]
    fn native_3a002cfe610b6b52(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a002cfe610b6b52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a002cfe610b6b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A002CFE610B6B52,
        GROUP_NAME,
        "count_rust_b_0_x_x_3a002cfe610b6b52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a002cfe610b6b52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a002cfe610b6b52)]
    fn rust_3a002cfe610b6b52(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a002cfe610b6b52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a002cfe610b6b52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A002CFE610B6B52,
        GROUP_NAME,
        "count_rust_b_0_x_x_3a002cfe610b6b52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a002cfe610b6b52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a002cfe610b6b52)]
    fn reference_3a002cfe610b6b52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a002cfe610b6b52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3a5a436710c5e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3A5A436710C5E66,
        GROUP_NAME,
        "count_rust_b_a_z_a_f3a5a436710c5e66"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3a5a436710c5e66)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3a5a436710c5e66)]
    fn rust_f3a5a436710c5e66(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3a5a436710c5e66"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3a5a436710c5e66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3A5A436710C5E66,
        GROUP_NAME,
        "count_rust_b_a_z_a_f3a5a436710c5e66"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3a5a436710c5e66)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3a5a436710c5e66)]
    fn reference_f3a5a436710c5e66(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3a5a436710c5e66"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19dfa1bee8021986(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_19DFA1BEE8021986,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_19dfa1bee8021986"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19dfa1bee8021986)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19dfa1bee8021986)]
    fn rust_19dfa1bee8021986(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19dfa1bee8021986"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19dfa1bee8021986(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19DFA1BEE8021986,
        GROUP_NAME,
        "count_rust_b_0_9a_fa_19dfa1bee8021986"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19dfa1bee8021986)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19dfa1bee8021986)]
    fn reference_19dfa1bee8021986(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19dfa1bee8021986"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9056cf9e5669d686(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9056CF9E5669D686,
        GROUP_NAME,
        "count_rust_b_0_9_0_9056cf9e5669d686"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9056cf9e5669d686)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9056cf9e5669d686)]
    fn rust_9056cf9e5669d686(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9056cf9e5669d686"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9056cf9e5669d686(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9056CF9E5669D686,
        GROUP_NAME,
        "count_rust_b_0_9_0_9056cf9e5669d686"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9056cf9e5669d686)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9056cf9e5669d686)]
    fn reference_9056cf9e5669d686(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9056cf9e5669d686"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2aa1307cf2b53bc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2AA1307CF2B53BC3,
        GROUP_NAME,
        "count_rust_b_0_9_0_2aa1307cf2b53bc3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2aa1307cf2b53bc3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2aa1307cf2b53bc3)]
    fn rust_2aa1307cf2b53bc3(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2aa1307cf2b53bc3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2aa1307cf2b53bc3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2AA1307CF2B53BC3,
        GROUP_NAME,
        "count_rust_b_0_9_0_2aa1307cf2b53bc3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2aa1307cf2b53bc3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2aa1307cf2b53bc3)]
    fn reference_2aa1307cf2b53bc3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2aa1307cf2b53bc3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f42ec184417c60f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F42EC184417C60F,
        GROUP_NAME,
        "count_rust_b_0x_0_9a_7f42ec184417c60f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f42ec184417c60f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f42ec184417c60f)]
    fn rust_7f42ec184417c60f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f42ec184417c60f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f42ec184417c60f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F42EC184417C60F,
        GROUP_NAME,
        "count_rust_b_0x_0_9a_7f42ec184417c60f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f42ec184417c60f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f42ec184417c60f)]
    fn reference_7f42ec184417c60f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f42ec184417c60f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3335ebd918d37835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3335EBD918D37835,
        GROUP_NAME,
        "count_rust_b_ba_t_c_3335ebd918d37835"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3335ebd918d37835)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3335ebd918d37835)]
    fn rust_3335ebd918d37835(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3335ebd918d37835"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3335ebd918d37835(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3335EBD918D37835,
        GROUP_NAME,
        "count_rust_b_ba_t_c_3335ebd918d37835"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3335ebd918d37835)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3335ebd918d37835)]
    fn reference_3335ebd918d37835(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3335ebd918d37835"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa6d33e45645c405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA6D33E45645C405,
        GROUP_NAME,
        "count_pcre_a_z_2_4_fa6d33e45645c405"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa6d33e45645c405)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa6d33e45645c405)]
    fn native_fa6d33e45645c405(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa6d33e45645c405"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa6d33e45645c405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA6D33E45645C405,
        GROUP_NAME,
        "count_rust_a_z_2_4_fa6d33e45645c405"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa6d33e45645c405)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa6d33e45645c405)]
    fn rust_fa6d33e45645c405(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa6d33e45645c405"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa6d33e45645c405(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA6D33E45645C405,
        GROUP_NAME,
        "count_rust_a_z_2_4_fa6d33e45645c405"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa6d33e45645c405)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa6d33e45645c405)]
    fn reference_fa6d33e45645c405(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa6d33e45645c405"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d453cc0148b8fc5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D453CC0148B8FC5F,
        GROUP_NAME,
        "count_rust_a_0_9a_f_d453cc0148b8fc5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d453cc0148b8fc5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d453cc0148b8fc5f)]
    fn rust_d453cc0148b8fc5f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d453cc0148b8fc5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d453cc0148b8fc5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D453CC0148B8FC5F,
        GROUP_NAME,
        "count_rust_a_0_9a_f_d453cc0148b8fc5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d453cc0148b8fc5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d453cc0148b8fc5f)]
    fn reference_d453cc0148b8fc5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d453cc0148b8fc5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6a3be7121f84780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6A3BE7121F84780,
        GROUP_NAME,
        "count_pcre_comments_feed_rss2_rdf_e6a3be7121f84780"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6a3be7121f84780)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6a3be7121f84780)]
    fn native_e6a3be7121f84780(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6a3be7121f84780"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6a3be7121f84780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6A3BE7121F84780,
        GROUP_NAME,
        "count_rust_comments_feed_rss2_rdf_e6a3be7121f84780"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6a3be7121f84780)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6a3be7121f84780)]
    fn rust_e6a3be7121f84780(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6a3be7121f84780"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6a3be7121f84780(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6A3BE7121F84780,
        GROUP_NAME,
        "count_rust_comments_feed_rss2_rdf_e6a3be7121f84780"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6a3be7121f84780)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6a3be7121f84780)]
    fn reference_e6a3be7121f84780(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6a3be7121f84780"
        );
        std::hint::black_box(result)
    }
    fn setup_native_708b5e729226c823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_708B5E729226C823,
        GROUP_NAME,
        "count_pcre_comments_feed_rss2_rdf_708b5e729226c823"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_708b5e729226c823)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_708b5e729226c823)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_708b5e729226c823)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_708b5e729226c823)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_708b5e729226c823)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_708b5e729226c823)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_708b5e729226c823)]
    #[bench::zero_run(args = (7usize), setup = setup_native_708b5e729226c823)]
    #[bench::space_run(args = (8usize), setup = setup_native_708b5e729226c823)]
    #[bench::newline_run(args = (9usize), setup = setup_native_708b5e729226c823)]
    #[bench::alternating(args = (10usize), setup = setup_native_708b5e729226c823)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_708b5e729226c823)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_708b5e729226c823)]
    fn native_708b5e729226c823(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_708b5e729226c823"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_708b5e729226c823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_708B5E729226C823,
        GROUP_NAME,
        "count_rust_comments_feed_rss2_rdf_708b5e729226c823"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_708b5e729226c823)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_708b5e729226c823)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_708b5e729226c823)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_708b5e729226c823)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_708b5e729226c823)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_708b5e729226c823)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_708b5e729226c823)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_708b5e729226c823)]
    #[bench::space_run(args = (8usize), setup = setup_rust_708b5e729226c823)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_708b5e729226c823)]
    #[bench::alternating(args = (10usize), setup = setup_rust_708b5e729226c823)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_708b5e729226c823)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_708b5e729226c823)]
    fn rust_708b5e729226c823(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_708b5e729226c823"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_708b5e729226c823(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_708B5E729226C823,
        GROUP_NAME,
        "count_rust_comments_feed_rss2_rdf_708b5e729226c823"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_708b5e729226c823)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_708b5e729226c823)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_708b5e729226c823)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_708b5e729226c823)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_708b5e729226c823)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_708b5e729226c823)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_708b5e729226c823)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_708b5e729226c823)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_708b5e729226c823)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_708b5e729226c823)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_708b5e729226c823)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_708b5e729226c823)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_708b5e729226c823)]
    fn reference_708b5e729226c823(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_708b5e729226c823"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f5b243ca5b6f02fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F5B243CA5B6F02FA,
        GROUP_NAME,
        "count_pcre_a_z_2_3_f5b243ca5b6f02fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f5b243ca5b6f02fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f5b243ca5b6f02fa)]
    fn native_f5b243ca5b6f02fa(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f5b243ca5b6f02fa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f5b243ca5b6f02fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F5B243CA5B6F02FA,
        GROUP_NAME,
        "count_rust_a_z_2_3_f5b243ca5b6f02fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f5b243ca5b6f02fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f5b243ca5b6f02fa)]
    fn rust_f5b243ca5b6f02fa(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f5b243ca5b6f02fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f5b243ca5b6f02fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F5B243CA5B6F02FA,
        GROUP_NAME,
        "count_rust_a_z_2_3_f5b243ca5b6f02fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f5b243ca5b6f02fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f5b243ca5b6f02fa)]
    fn reference_f5b243ca5b6f02fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f5b243ca5b6f02fa"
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
                criterion::BenchmarkId::new(NATIVE_FCAD26051AABABA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcad26051aababa7(regime);
                    bencher.iter(|| native_fcad26051aababa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCAD26051AABABA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcad26051aababa7(regime);
                    bencher.iter(|| rust_fcad26051aababa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCAD26051AABABA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcad26051aababa7(regime);
                    bencher.iter(|| reference_fcad26051aababa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_52D0AAD16D2F43AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_52d0aad16d2f43ab(regime);
                    bencher.iter(|| native_52d0aad16d2f43ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52D0AAD16D2F43AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52d0aad16d2f43ab(regime);
                    bencher.iter(|| rust_52d0aad16d2f43ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52D0AAD16D2F43AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52d0aad16d2f43ab(regime);
                    bencher.iter(|| reference_52d0aad16d2f43ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3FF394C0C359D85.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3ff394c0c359d85(regime);
                    bencher.iter(|| rust_e3ff394c0c359d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3FF394C0C359D85.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3ff394c0c359d85(regime);
                    bencher.iter(|| reference_e3ff394c0c359d85(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_316D4F0A3D3FADC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_316d4f0a3d3fadc5(regime);
                    bencher.iter(|| native_316d4f0a3d3fadc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_316D4F0A3D3FADC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_316d4f0a3d3fadc5(regime);
                    bencher.iter(|| rust_316d4f0a3d3fadc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_316D4F0A3D3FADC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_316d4f0a3d3fadc5(regime);
                    bencher.iter(|| reference_316d4f0a3d3fadc5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6BA10FA3BA7DE5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6ba10fa3ba7de5c(regime);
                    bencher.iter(|| native_f6ba10fa3ba7de5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F6BA10FA3BA7DE5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f6ba10fa3ba7de5c(regime);
                    bencher.iter(|| rust_f6ba10fa3ba7de5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F6BA10FA3BA7DE5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f6ba10fa3ba7de5c(regime);
                    bencher.iter(|| reference_f6ba10fa3ba7de5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AADBEC62E9BC749D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aadbec62e9bc749d(regime);
                    bencher.iter(|| native_aadbec62e9bc749d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AADBEC62E9BC749D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aadbec62e9bc749d(regime);
                    bencher.iter(|| rust_aadbec62e9bc749d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AADBEC62E9BC749D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aadbec62e9bc749d(regime);
                    bencher.iter(|| reference_aadbec62e9bc749d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E9DE083CB1ECC164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e9de083cb1ecc164(regime);
                    bencher.iter(|| native_e9de083cb1ecc164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E9DE083CB1ECC164.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e9de083cb1ecc164(regime);
                    bencher.iter(|| rust_e9de083cb1ecc164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E9DE083CB1ECC164.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e9de083cb1ecc164(regime);
                    bencher.iter(|| reference_e9de083cb1ecc164(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C15579123F5409BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c15579123f5409bc(regime);
                    bencher.iter(|| native_c15579123f5409bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C15579123F5409BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c15579123f5409bc(regime);
                    bencher.iter(|| rust_c15579123f5409bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C15579123F5409BC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c15579123f5409bc(regime);
                    bencher.iter(|| reference_c15579123f5409bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A8E2932F2F85AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a8e2932f2f85ac0(regime);
                    bencher.iter(|| native_7a8e2932f2f85ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7A8E2932F2F85AC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7a8e2932f2f85ac0(regime);
                    bencher.iter(|| rust_7a8e2932f2f85ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7A8E2932F2F85AC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7a8e2932f2f85ac0(regime);
                    bencher.iter(|| reference_7a8e2932f2f85ac0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F22C5A5D4A7388EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f22c5a5d4a7388ea(regime);
                    bencher.iter(|| native_f22c5a5d4a7388ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F22C5A5D4A7388EA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f22c5a5d4a7388ea(regime);
                    bencher.iter(|| rust_f22c5a5d4a7388ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F22C5A5D4A7388EA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f22c5a5d4a7388ea(regime);
                    bencher.iter(|| reference_f22c5a5d4a7388ea(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8FC597FC743EE66D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8fc597fc743ee66d(regime);
                    bencher.iter(|| native_8fc597fc743ee66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8FC597FC743EE66D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8fc597fc743ee66d(regime);
                    bencher.iter(|| rust_8fc597fc743ee66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8FC597FC743EE66D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8fc597fc743ee66d(regime);
                    bencher.iter(|| reference_8fc597fc743ee66d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6A33E170DDE2C1AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a33e170dde2c1af(regime);
                    bencher.iter(|| native_6a33e170dde2c1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A33E170DDE2C1AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a33e170dde2c1af(regime);
                    bencher.iter(|| rust_6a33e170dde2c1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A33E170DDE2C1AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a33e170dde2c1af(regime);
                    bencher.iter(|| reference_6a33e170dde2c1af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6947FB9409E249DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6947fb9409e249df(regime);
                    bencher.iter(|| rust_6947fb9409e249df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6947FB9409E249DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6947fb9409e249df(regime);
                    bencher.iter(|| reference_6947fb9409e249df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A002CFE610B6B52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a002cfe610b6b52(regime);
                    bencher.iter(|| native_3a002cfe610b6b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A002CFE610B6B52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a002cfe610b6b52(regime);
                    bencher.iter(|| rust_3a002cfe610b6b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A002CFE610B6B52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a002cfe610b6b52(regime);
                    bencher.iter(|| reference_3a002cfe610b6b52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3A5A436710C5E66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3a5a436710c5e66(regime);
                    bencher.iter(|| rust_f3a5a436710c5e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3A5A436710C5E66.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3a5a436710c5e66(regime);
                    bencher.iter(|| reference_f3a5a436710c5e66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19DFA1BEE8021986.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19dfa1bee8021986(regime);
                    bencher.iter(|| rust_19dfa1bee8021986(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19DFA1BEE8021986.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19dfa1bee8021986(regime);
                    bencher.iter(|| reference_19dfa1bee8021986(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9056CF9E5669D686.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9056cf9e5669d686(regime);
                    bencher.iter(|| rust_9056cf9e5669d686(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9056CF9E5669D686.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9056cf9e5669d686(regime);
                    bencher.iter(|| reference_9056cf9e5669d686(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2AA1307CF2B53BC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2aa1307cf2b53bc3(regime);
                    bencher.iter(|| rust_2aa1307cf2b53bc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2AA1307CF2B53BC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2aa1307cf2b53bc3(regime);
                    bencher.iter(|| reference_2aa1307cf2b53bc3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F42EC184417C60F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f42ec184417c60f(regime);
                    bencher.iter(|| rust_7f42ec184417c60f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F42EC184417C60F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f42ec184417c60f(regime);
                    bencher.iter(|| reference_7f42ec184417c60f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3335EBD918D37835.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3335ebd918d37835(regime);
                    bencher.iter(|| rust_3335ebd918d37835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3335EBD918D37835.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3335ebd918d37835(regime);
                    bencher.iter(|| reference_3335ebd918d37835(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA6D33E45645C405.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa6d33e45645c405(regime);
                    bencher.iter(|| native_fa6d33e45645c405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA6D33E45645C405.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa6d33e45645c405(regime);
                    bencher.iter(|| rust_fa6d33e45645c405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA6D33E45645C405.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa6d33e45645c405(regime);
                    bencher.iter(|| reference_fa6d33e45645c405(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D453CC0148B8FC5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d453cc0148b8fc5f(regime);
                    bencher.iter(|| rust_d453cc0148b8fc5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D453CC0148B8FC5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d453cc0148b8fc5f(regime);
                    bencher.iter(|| reference_d453cc0148b8fc5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6A3BE7121F84780.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6a3be7121f84780(regime);
                    bencher.iter(|| native_e6a3be7121f84780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6A3BE7121F84780.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6a3be7121f84780(regime);
                    bencher.iter(|| rust_e6a3be7121f84780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6A3BE7121F84780.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6a3be7121f84780(regime);
                    bencher.iter(|| reference_e6a3be7121f84780(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_708B5E729226C823.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_708b5e729226c823(regime);
                    bencher.iter(|| native_708b5e729226c823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_708B5E729226C823.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_708b5e729226c823(regime);
                    bencher.iter(|| rust_708b5e729226c823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_708B5E729226C823.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_708b5e729226c823(regime);
                    bencher.iter(|| reference_708b5e729226c823(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F5B243CA5B6F02FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f5b243ca5b6f02fa(regime);
                    bencher.iter(|| native_f5b243ca5b6f02fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F5B243CA5B6F02FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f5b243ca5b6f02fa(regime);
                    bencher.iter(|| rust_f5b243ca5b6f02fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F5B243CA5B6F02FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f5b243ca5b6f02fa(regime);
                    bencher.iter(|| reference_f5b243ca5b6f02fa(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FCAD26051AABABA7 , RUST_FCAD26051AABABA7 , REFERENCE_FCAD26051AABABA7 , NATIVE_52D0AAD16D2F43AB , RUST_52D0AAD16D2F43AB , REFERENCE_52D0AAD16D2F43AB , RUST_E3FF394C0C359D85 , REFERENCE_E3FF394C0C359D85 , NATIVE_316D4F0A3D3FADC5 , RUST_316D4F0A3D3FADC5 , REFERENCE_316D4F0A3D3FADC5 , NATIVE_F6BA10FA3BA7DE5C , RUST_F6BA10FA3BA7DE5C , REFERENCE_F6BA10FA3BA7DE5C , NATIVE_AADBEC62E9BC749D , RUST_AADBEC62E9BC749D , REFERENCE_AADBEC62E9BC749D , NATIVE_E9DE083CB1ECC164 , RUST_E9DE083CB1ECC164 , REFERENCE_E9DE083CB1ECC164 , NATIVE_C15579123F5409BC , RUST_C15579123F5409BC , REFERENCE_C15579123F5409BC , NATIVE_7A8E2932F2F85AC0 , RUST_7A8E2932F2F85AC0 , REFERENCE_7A8E2932F2F85AC0 , NATIVE_F22C5A5D4A7388EA , RUST_F22C5A5D4A7388EA , REFERENCE_F22C5A5D4A7388EA , NATIVE_8FC597FC743EE66D , RUST_8FC597FC743EE66D , REFERENCE_8FC597FC743EE66D , NATIVE_6A33E170DDE2C1AF , RUST_6A33E170DDE2C1AF , REFERENCE_6A33E170DDE2C1AF , RUST_6947FB9409E249DF , REFERENCE_6947FB9409E249DF , NATIVE_3A002CFE610B6B52 , RUST_3A002CFE610B6B52 , REFERENCE_3A002CFE610B6B52 , RUST_F3A5A436710C5E66 , REFERENCE_F3A5A436710C5E66 , RUST_19DFA1BEE8021986 , REFERENCE_19DFA1BEE8021986 , RUST_9056CF9E5669D686 , REFERENCE_9056CF9E5669D686 , RUST_2AA1307CF2B53BC3 , REFERENCE_2AA1307CF2B53BC3 , RUST_7F42EC184417C60F , REFERENCE_7F42EC184417C60F , RUST_3335EBD918D37835 , REFERENCE_3335EBD918D37835 , NATIVE_FA6D33E45645C405 , RUST_FA6D33E45645C405 , REFERENCE_FA6D33E45645C405 , RUST_D453CC0148B8FC5F , REFERENCE_D453CC0148B8FC5F , NATIVE_E6A3BE7121F84780 , RUST_E6A3BE7121F84780 , REFERENCE_E6A3BE7121F84780 , NATIVE_708B5E729226C823 , RUST_708B5E729226C823 , REFERENCE_708B5E729226C823 , NATIVE_F5B243CA5B6F02FA , RUST_F5B243CA5B6F02FA , REFERENCE_F5B243CA5B6F02FA] , } , } ,);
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
