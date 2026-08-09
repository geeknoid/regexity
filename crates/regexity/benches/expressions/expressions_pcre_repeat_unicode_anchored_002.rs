//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_002";
regexity::regex!(Native0, "^(1(\\.0)?(\\.1)?$).*$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(1(\\.0)?(\\.1)?$).*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(Box(?: Sync)?)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(Box(?: Sync)?)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^(https?:\\/\\/)(.*):(.*)@(.*?)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^(https?:\\/\\/)(.*):(.*)@(.*?)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\A(https?://)[\\S]+\\z", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\A(https?://)[\\S]+\\z", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^(Podcast ?Addict)/v(\\d+) ", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^(Podcast ?Addict)/v(\\d+) ", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^(https?://\\S+)(\\s?)$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^(https?://\\S+)(\\s?)$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^([!~])(.)([\\x00-\\xff]*)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^([!~])(.)([\\x00-\\xff]*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "\\A([+-])[[:blank:]]+(.*)\\z", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "\\A([+-])[[:blank:]]+(.*)\\z", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^([BbNnFf])[\\s]*\\z", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^([BbNnFf])[\\s]*\\z", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^([WwYyTt])[\\s]*\\z", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^([WwYyTt])[\\s]*\\z", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "\\A([A-Za-z]):/(.+)\\z", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "\\A([A-Za-z]):/(.+)\\z", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^(.+?)(\\(.*?\\))]$", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^(.+?)(\\(.*?\\))]$", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(.+?)\\s+as\\s+(\\w+)$", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(.+?)\\s+as\\s+(\\w+)$", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(?<name>[^<]+?)[ \\t]*<(?<email>[^>]+?)>$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(?<name>[^<]+?)[ \\t]*<(?<email>[^>]+?)>$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(.+?)\\s*\\[(\\w+)\\].+?(\\d+)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(.+?)\\s*\\[(\\w+)\\].+?(\\d+)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(.+?); marked by <-- HERE in m/(.+?) <-- HERE",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(.+?); marked by <-- HERE in m/(.+?) <-- HERE",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(.+?)--(.+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(.+?)--(.+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\A([\\w-]+?)=(.+)\\z", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\A([\\w-]+?)=(.+)\\z", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(.+?)\\(([^(]+)\\)$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(.+?)\\(([^(]+)\\)$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^(.+?)\\\\\\{(.+)\\}$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^(.+?)\\\\\\{(.+)\\}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^(.+?)\\n(.*?)\\n([^>]*)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^(.+?)\\n(.*?)\\n([^>]*)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(.+?)\\((.*?)\\)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(.+?)\\((.*?)\\)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^(.+?)\\n([^>]*)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^(.+?)\\n([^>]*)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "^([`'\".,!?:;(\\[{<]+)([^`'\".,!?:;(\\[{<]\\S*)$",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "^([`'\".,!?:;(\\[{<]+)([^`'\".,!?:;(\\[{<]\\S*)$",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^([0-9]+)(\\w)\\w*$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^([0-9]+)(\\w)\\w*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^([0-9]+)\\s*([smhdw])", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^([0-9]+)\\s*([smhdw])", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^([0-9]+)\\s*([sd])$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^([0-9]+)\\s*([sd])$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^([0-9\\.]+)\\s*([KMGT]?)I?B?$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^([0-9\\.]+)\\s*([KMGT]?)I?B?$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^([0-9a-f]+)[^\\r\\n]*\\r\\n", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^([0-9a-f]+)[^\\r\\n]*\\r\\n", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^([a-z]+) ([0-9:,]+)\\s*", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^([a-z]+) ([0-9:,]+)\\s*", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^([a-z]+)-(\\d+)$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^([a-z]+)-(\\d+)$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^([[:alnum:]]+)\\*([0-9]*)(\\*?)=\"*([^\"]+)\"*",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^([[:alnum:]]+)\\*([0-9]*)(\\*?)=\"*([^\"]+)\"*",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8975usize,
        id: "968ff42aeca4fa32",
        pattern: "^(1(\\.0)?(\\.1)?$).*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/EventListener/API/SSLMiddlewareListener.php",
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
        index: 9535usize,
        id: "78cd9753c0356b4c",
        pattern: "^(Box(?: Sync)?)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10178usize,
        id: "f44fea983400dcbc",
        pattern: "^(https?:\\/\\/)(.*):(.*)@(.*?)",
        engine: "PHP PCRE2",
        url: "https://github.com/php-webdriver/php-webdriver/blob/ac0662863aa120b4f645869f584013e4c4dba46a/lib/Remote/HttpCommandExecutor.php",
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
        index: 7050usize,
        id: "ea5871ec69293a37",
        pattern: "\\A(https?://)[\\S]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/email_cook.rb",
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
        index: 9585usize,
        id: "0c21c623dee7ac55",
        pattern: "^(Podcast ?Addict)/v(\\d+) ",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10176usize,
        id: "ae6510c879877199",
        pattern: "^(https?://\\S+)(\\s?)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
        index: 9615usize,
        id: "c319ce475c15be08",
        pattern: "^([!~])(.)([\\x00-\\xff]*)",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/lib/dumpvar.pl",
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
        index: 7026usize,
        id: "27773f44ec7a94c7",
        pattern: "\\A([+-])[[:blank:]]+(.*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/patterns.rb",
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
        index: 9712usize,
        id: "712595660dd39317",
        pattern: "^([BbNnFf])[\\s]*\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/markasjunk/drivers/amavis_blacklist.php",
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
        index: 9714usize,
        id: "b7a05f5ad01c3627",
        pattern: "^([WwYyTt])[\\s]*\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/markasjunk/drivers/amavis_blacklist.php",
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
        index: 7031usize,
        id: "6a4cff2a259bd49e",
        pattern: "\\A([A-Za-z]):/(.+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 8930usize,
        id: "3a9912651f6cd1a8",
        pattern: "^(.+?)(\\(.*?\\))]$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Query/Grammars/SqlServerGrammar.php",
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
        index: 8949usize,
        id: "455212f0519a472f",
        pattern: "^(.+?)\\s+as\\s+(\\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Input/File/InputFileType.php",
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
        index: 9360usize,
        id: "063ceb8dd2fe7302",
        pattern: "^(?<name>[^<]+?)[ \\t]*<(?<email>[^>]+?)>$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/utils.rb",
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
        index: 8948usize,
        id: "495f74f2b94d7fde",
        pattern: "^(.+?)\\s*\\[(\\w+)\\].+?(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/CodonUsage/IO.pm",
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
        index: 8936usize,
        id: "35edc4de26a21d88",
        pattern: "^(.+?); marked by <-- HERE in m/(.+?) <-- HERE",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/lib/App/Ack.pm",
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
        index: 8933usize,
        id: "57dda98000b44f7c",
        pattern: "^(.+?)--(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/provider/package/openbsd.rb",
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
        index: 7032usize,
        id: "4c86d0a483896bdc",
        pattern: "\\A([\\w-]+?)=(.+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/CocoaPods/CocoaPods/blob/b80e113e28a7e23cd6dbc169f0c923f6b48bf7a2/lib/cocoapods/target/build_settings.rb",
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
        index: 8940usize,
        id: "5e3f7e88511e89ab",
        pattern: "^(.+?)\\(([^(]+)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 8943usize,
        id: "f75dfe7666612724",
        pattern: "^(.+?)\\\\\\{(.+)\\}$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Input/File/InputFileType.php",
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
        index: 8944usize,
        id: "2ba08a39e13aae55",
        pattern: "^(.+?)\\n(.*?)\\n([^>]*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/pir.pm",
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
        index: 8939usize,
        id: "23b4724878afbba9",
        pattern: "^(.+?)\\((.*?)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_db.php",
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
        index: 8945usize,
        id: "3e4c64bcba621d2b",
        pattern: "^(.+?)\\n([^>]*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/qual.pm",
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
        index: 9819usize,
        id: "06f70d5b6d4a30b5",
        pattern: "^([`'\".,!?:;(\\[{<]+)([^`'\".,!?:;(\\[{<]\\S*)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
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
        index: 9659usize,
        id: "6f05555baad3f33a",
        pattern: "^([0-9]+)(\\w)\\w*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/type/tidy.rb",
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
        index: 9667usize,
        id: "8c2ad847b3df9b02",
        pattern: "^([0-9]+)\\s*([smhdw])",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/bootstrap.php",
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
        index: 9666usize,
        id: "8c68cb08de2e2f52",
        pattern: "^([0-9]+)\\s*([sd])$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_vacation.php",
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
        index: 9654usize,
        id: "5b1062f48cff58b2",
        pattern: "^([0-9\\.]+)\\s*([KMGT]?)I?B?$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/bootstrap.php",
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
        index: 9681usize,
        id: "4ae56d882385e443",
        pattern: "^([0-9a-f]+)[^\\r\\n]*\\r\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-http.php",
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
        index: 9860usize,
        id: "b6cd1144c9398614",
        pattern: "^([a-z]+) ([0-9:,]+)\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_result_index.php",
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
        index: 9861usize,
        id: "afcc963a0e86c40e",
        pattern: "^([a-z]+)-(\\d+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Style/TailwindStylesheet.php",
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
        index: 9716usize,
        id: "b32b013e211a75be",
        pattern: "^([[:alnum:]]+)\\*([0-9]*)(\\*?)=\"*([^\"]+)\"*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_mime_decode.php",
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
    fn setup_native_968ff42aeca4fa32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_968FF42AECA4FA32,
        GROUP_NAME,
        "count_pcre_1_0_1_968ff42aeca4fa32"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::zero_run(args = (7usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::space_run(args = (8usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::newline_run(args = (9usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::alternating(args = (10usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_968ff42aeca4fa32)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_968ff42aeca4fa32)]
    fn native_968ff42aeca4fa32(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_968ff42aeca4fa32"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_968ff42aeca4fa32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_968FF42AECA4FA32, GROUP_NAME, "count_rust_1_0_1_968ff42aeca4fa32")]
    #[bench::empty(args = (0usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::space_run(args = (8usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::alternating(args = (10usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_968ff42aeca4fa32)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_968ff42aeca4fa32)]
    fn rust_968ff42aeca4fa32(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_968ff42aeca4fa32"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_968ff42aeca4fa32(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_968FF42AECA4FA32,
        GROUP_NAME,
        "count_rust_1_0_1_968ff42aeca4fa32"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_968ff42aeca4fa32)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_968ff42aeca4fa32)]
    fn reference_968ff42aeca4fa32(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_968ff42aeca4fa32"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78cd9753c0356b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78CD9753C0356B4C,
        GROUP_NAME,
        "count_pcre_box_sync_d_d_78cd9753c0356b4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78cd9753c0356b4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78cd9753c0356b4c)]
    fn native_78cd9753c0356b4c(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78cd9753c0356b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78cd9753c0356b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78CD9753C0356B4C,
        GROUP_NAME,
        "count_rust_box_sync_d_d_78cd9753c0356b4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78cd9753c0356b4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78cd9753c0356b4c)]
    fn rust_78cd9753c0356b4c(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78cd9753c0356b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78cd9753c0356b4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78CD9753C0356B4C,
        GROUP_NAME,
        "count_rust_box_sync_d_d_78cd9753c0356b4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78cd9753c0356b4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78cd9753c0356b4c)]
    fn reference_78cd9753c0356b4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78cd9753c0356b4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f44fea983400dcbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F44FEA983400DCBC,
        GROUP_NAME,
        "count_pcre_https_f44fea983400dcbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::space_run(args = (8usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::alternating(args = (10usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f44fea983400dcbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f44fea983400dcbc)]
    fn native_f44fea983400dcbc(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f44fea983400dcbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f44fea983400dcbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F44FEA983400DCBC, GROUP_NAME, "count_rust_https_f44fea983400dcbc")]
    #[bench::empty(args = (0usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f44fea983400dcbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f44fea983400dcbc)]
    fn rust_f44fea983400dcbc(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f44fea983400dcbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f44fea983400dcbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F44FEA983400DCBC,
        GROUP_NAME,
        "count_rust_https_f44fea983400dcbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f44fea983400dcbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f44fea983400dcbc)]
    fn reference_f44fea983400dcbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f44fea983400dcbc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea5871ec69293a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA5871EC69293A37,
        GROUP_NAME,
        "count_pcre_a_https_s_z_ea5871ec69293a37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea5871ec69293a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea5871ec69293a37)]
    fn native_ea5871ec69293a37(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea5871ec69293a37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea5871ec69293a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EA5871EC69293A37,
        GROUP_NAME,
        "count_rust_a_https_s_z_ea5871ec69293a37"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea5871ec69293a37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea5871ec69293a37)]
    fn rust_ea5871ec69293a37(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea5871ec69293a37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea5871ec69293a37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA5871EC69293A37,
        GROUP_NAME,
        "count_rust_a_https_s_z_ea5871ec69293a37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea5871ec69293a37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea5871ec69293a37)]
    fn reference_ea5871ec69293a37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea5871ec69293a37"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c21c623dee7ac55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C21C623DEE7AC55,
        GROUP_NAME,
        "count_pcre_podcast_addict_v_d_0c21c623dee7ac55"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c21c623dee7ac55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c21c623dee7ac55)]
    fn native_0c21c623dee7ac55(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c21c623dee7ac55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c21c623dee7ac55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C21C623DEE7AC55,
        GROUP_NAME,
        "count_rust_podcast_addict_v_d_0c21c623dee7ac55"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c21c623dee7ac55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c21c623dee7ac55)]
    fn rust_0c21c623dee7ac55(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c21c623dee7ac55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c21c623dee7ac55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C21C623DEE7AC55,
        GROUP_NAME,
        "count_rust_podcast_addict_v_d_0c21c623dee7ac55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c21c623dee7ac55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c21c623dee7ac55)]
    fn reference_0c21c623dee7ac55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c21c623dee7ac55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae6510c879877199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE6510C879877199,
        GROUP_NAME,
        "count_pcre_https_s_s_ae6510c879877199"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae6510c879877199)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae6510c879877199)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae6510c879877199)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae6510c879877199)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae6510c879877199)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae6510c879877199)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae6510c879877199)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae6510c879877199)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae6510c879877199)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae6510c879877199)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae6510c879877199)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae6510c879877199)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae6510c879877199)]
    fn native_ae6510c879877199(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae6510c879877199"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae6510c879877199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE6510C879877199,
        GROUP_NAME,
        "count_rust_https_s_s_ae6510c879877199"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae6510c879877199)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae6510c879877199)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae6510c879877199)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae6510c879877199)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae6510c879877199)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae6510c879877199)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae6510c879877199)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae6510c879877199)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae6510c879877199)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae6510c879877199)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae6510c879877199)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae6510c879877199)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae6510c879877199)]
    fn rust_ae6510c879877199(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae6510c879877199"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae6510c879877199(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE6510C879877199,
        GROUP_NAME,
        "count_rust_https_s_s_ae6510c879877199"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae6510c879877199)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae6510c879877199)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae6510c879877199)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae6510c879877199)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae6510c879877199)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae6510c879877199)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae6510c879877199)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae6510c879877199)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae6510c879877199)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae6510c879877199)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae6510c879877199)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae6510c879877199)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae6510c879877199)]
    fn reference_ae6510c879877199(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae6510c879877199"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c319ce475c15be08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C319CE475C15BE08,
        GROUP_NAME,
        "count_pcre_x00_xff_c319ce475c15be08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c319ce475c15be08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c319ce475c15be08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c319ce475c15be08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c319ce475c15be08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c319ce475c15be08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c319ce475c15be08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c319ce475c15be08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c319ce475c15be08)]
    #[bench::space_run(args = (8usize), setup = setup_native_c319ce475c15be08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c319ce475c15be08)]
    #[bench::alternating(args = (10usize), setup = setup_native_c319ce475c15be08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c319ce475c15be08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c319ce475c15be08)]
    fn native_c319ce475c15be08(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c319ce475c15be08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c319ce475c15be08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C319CE475C15BE08,
        GROUP_NAME,
        "count_rust_x00_xff_c319ce475c15be08"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c319ce475c15be08)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c319ce475c15be08)]
    fn rust_c319ce475c15be08(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c319ce475c15be08"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c319ce475c15be08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C319CE475C15BE08,
        GROUP_NAME,
        "count_rust_x00_xff_c319ce475c15be08"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c319ce475c15be08)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c319ce475c15be08)]
    fn reference_c319ce475c15be08(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c319ce475c15be08"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_27773f44ec7a94c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_27773F44EC7A94C7,
        GROUP_NAME,
        "count_rust_a_blank_z_27773f44ec7a94c7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_27773f44ec7a94c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_27773f44ec7a94c7)]
    fn rust_27773f44ec7a94c7(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_27773f44ec7a94c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_27773f44ec7a94c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_27773F44EC7A94C7,
        GROUP_NAME,
        "count_rust_a_blank_z_27773f44ec7a94c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_27773f44ec7a94c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_27773f44ec7a94c7)]
    fn reference_27773f44ec7a94c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_27773f44ec7a94c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_712595660dd39317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_712595660DD39317,
        GROUP_NAME,
        "count_rust_bbnnff_s_z_712595660dd39317"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_712595660dd39317)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_712595660dd39317)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_712595660dd39317)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_712595660dd39317)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_712595660dd39317)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_712595660dd39317)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_712595660dd39317)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_712595660dd39317)]
    #[bench::space_run(args = (8usize), setup = setup_rust_712595660dd39317)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_712595660dd39317)]
    #[bench::alternating(args = (10usize), setup = setup_rust_712595660dd39317)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_712595660dd39317)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_712595660dd39317)]
    fn rust_712595660dd39317(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_712595660dd39317"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_712595660dd39317(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_712595660DD39317,
        GROUP_NAME,
        "count_rust_bbnnff_s_z_712595660dd39317"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_712595660dd39317)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_712595660dd39317)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_712595660dd39317)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_712595660dd39317)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_712595660dd39317)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_712595660dd39317)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_712595660dd39317)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_712595660dd39317)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_712595660dd39317)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_712595660dd39317)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_712595660dd39317)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_712595660dd39317)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_712595660dd39317)]
    fn reference_712595660dd39317(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_712595660dd39317"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7a05f5ad01c3627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7A05F5AD01C3627,
        GROUP_NAME,
        "count_rust_wwyytt_s_z_b7a05f5ad01c3627"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7a05f5ad01c3627)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7a05f5ad01c3627)]
    fn rust_b7a05f5ad01c3627(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7a05f5ad01c3627"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7a05f5ad01c3627(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7A05F5AD01C3627,
        GROUP_NAME,
        "count_rust_wwyytt_s_z_b7a05f5ad01c3627"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7a05f5ad01c3627)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7a05f5ad01c3627)]
    fn reference_b7a05f5ad01c3627(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7a05f5ad01c3627"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a4cff2a259bd49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6A4CFF2A259BD49E,
        GROUP_NAME,
        "count_rust_a_a_za_z_6a4cff2a259bd49e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a4cff2a259bd49e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a4cff2a259bd49e)]
    fn rust_6a4cff2a259bd49e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a4cff2a259bd49e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a4cff2a259bd49e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A4CFF2A259BD49E,
        GROUP_NAME,
        "count_rust_a_a_za_z_6a4cff2a259bd49e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a4cff2a259bd49e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a4cff2a259bd49e)]
    fn reference_6a4cff2a259bd49e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a4cff2a259bd49e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3a9912651f6cd1a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3A9912651F6CD1A8,
        GROUP_NAME,
        "count_pcre_pattern_3a9912651f6cd1a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3a9912651f6cd1a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3a9912651f6cd1a8)]
    fn native_3a9912651f6cd1a8(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3a9912651f6cd1a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3a9912651f6cd1a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3A9912651F6CD1A8,
        GROUP_NAME,
        "count_rust_pattern_3a9912651f6cd1a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3a9912651f6cd1a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3a9912651f6cd1a8)]
    fn rust_3a9912651f6cd1a8(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3a9912651f6cd1a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3a9912651f6cd1a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3A9912651F6CD1A8,
        GROUP_NAME,
        "count_rust_pattern_3a9912651f6cd1a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3a9912651f6cd1a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3a9912651f6cd1a8)]
    fn reference_3a9912651f6cd1a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3a9912651f6cd1a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_455212f0519a472f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_455212F0519A472F,
        GROUP_NAME,
        "count_pcre_s_as_s_w_455212f0519a472f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_455212f0519a472f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_455212f0519a472f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_455212f0519a472f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_455212f0519a472f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_455212f0519a472f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_455212f0519a472f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_455212f0519a472f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_455212f0519a472f)]
    #[bench::space_run(args = (8usize), setup = setup_native_455212f0519a472f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_455212f0519a472f)]
    #[bench::alternating(args = (10usize), setup = setup_native_455212f0519a472f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_455212f0519a472f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_455212f0519a472f)]
    fn native_455212f0519a472f(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_455212f0519a472f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_455212f0519a472f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_455212F0519A472F,
        GROUP_NAME,
        "count_rust_s_as_s_w_455212f0519a472f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_455212f0519a472f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_455212f0519a472f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_455212f0519a472f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_455212f0519a472f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_455212f0519a472f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_455212f0519a472f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_455212f0519a472f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_455212f0519a472f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_455212f0519a472f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_455212f0519a472f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_455212f0519a472f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_455212f0519a472f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_455212f0519a472f)]
    fn rust_455212f0519a472f(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_455212f0519a472f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_455212f0519a472f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_455212F0519A472F,
        GROUP_NAME,
        "count_rust_s_as_s_w_455212f0519a472f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_455212f0519a472f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_455212f0519a472f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_455212f0519a472f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_455212f0519a472f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_455212f0519a472f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_455212f0519a472f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_455212f0519a472f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_455212f0519a472f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_455212f0519a472f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_455212f0519a472f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_455212f0519a472f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_455212f0519a472f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_455212f0519a472f)]
    fn reference_455212f0519a472f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_455212f0519a472f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_063ceb8dd2fe7302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_063CEB8DD2FE7302,
        GROUP_NAME,
        "count_pcre_name_t_email_063ceb8dd2fe7302"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::zero_run(args = (7usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::space_run(args = (8usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::newline_run(args = (9usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::alternating(args = (10usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_063ceb8dd2fe7302)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_063ceb8dd2fe7302)]
    fn native_063ceb8dd2fe7302(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_063ceb8dd2fe7302"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_063ceb8dd2fe7302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_063CEB8DD2FE7302,
        GROUP_NAME,
        "count_rust_name_t_email_063ceb8dd2fe7302"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::space_run(args = (8usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::alternating(args = (10usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_063ceb8dd2fe7302)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_063ceb8dd2fe7302)]
    fn rust_063ceb8dd2fe7302(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_063ceb8dd2fe7302"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_063ceb8dd2fe7302(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_063CEB8DD2FE7302,
        GROUP_NAME,
        "count_rust_name_t_email_063ceb8dd2fe7302"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_063ceb8dd2fe7302)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_063ceb8dd2fe7302)]
    fn reference_063ceb8dd2fe7302(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_063ceb8dd2fe7302"
        );
        std::hint::black_box(result)
    }
    fn setup_native_495f74f2b94d7fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_495F74F2B94D7FDE,
        GROUP_NAME,
        "count_pcre_s_w_d_495f74f2b94d7fde"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::zero_run(args = (7usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::space_run(args = (8usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::newline_run(args = (9usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::alternating(args = (10usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_495f74f2b94d7fde)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_495f74f2b94d7fde)]
    fn native_495f74f2b94d7fde(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_495f74f2b94d7fde"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_495f74f2b94d7fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_495F74F2B94D7FDE, GROUP_NAME, "count_rust_s_w_d_495f74f2b94d7fde")]
    #[bench::empty(args = (0usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::space_run(args = (8usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::alternating(args = (10usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_495f74f2b94d7fde)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_495f74f2b94d7fde)]
    fn rust_495f74f2b94d7fde(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_495f74f2b94d7fde"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_495f74f2b94d7fde(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_495F74F2B94D7FDE,
        GROUP_NAME,
        "count_rust_s_w_d_495f74f2b94d7fde"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_495f74f2b94d7fde)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_495f74f2b94d7fde)]
    fn reference_495f74f2b94d7fde(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_495f74f2b94d7fde"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35edc4de26a21d88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35EDC4DE26A21D88,
        GROUP_NAME,
        "count_pcre_marked_by_here_in_35edc4de26a21d88"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::space_run(args = (8usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::alternating(args = (10usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35edc4de26a21d88)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35edc4de26a21d88)]
    fn native_35edc4de26a21d88(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35edc4de26a21d88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35edc4de26a21d88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35EDC4DE26A21D88,
        GROUP_NAME,
        "count_rust_marked_by_here_in_35edc4de26a21d88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35edc4de26a21d88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35edc4de26a21d88)]
    fn rust_35edc4de26a21d88(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35edc4de26a21d88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35edc4de26a21d88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35EDC4DE26A21D88,
        GROUP_NAME,
        "count_rust_marked_by_here_in_35edc4de26a21d88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35edc4de26a21d88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35edc4de26a21d88)]
    fn reference_35edc4de26a21d88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35edc4de26a21d88"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57dda98000b44f7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57DDA98000B44F7C,
        GROUP_NAME,
        "count_pcre_pattern_57dda98000b44f7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::space_run(args = (8usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::alternating(args = (10usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57dda98000b44f7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57dda98000b44f7c)]
    fn native_57dda98000b44f7c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57dda98000b44f7c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_57dda98000b44f7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_57DDA98000B44F7C,
        GROUP_NAME,
        "count_rust_pattern_57dda98000b44f7c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_57dda98000b44f7c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_57dda98000b44f7c)]
    fn rust_57dda98000b44f7c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_57dda98000b44f7c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_57dda98000b44f7c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_57DDA98000B44F7C,
        GROUP_NAME,
        "count_rust_pattern_57dda98000b44f7c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_57dda98000b44f7c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_57dda98000b44f7c)]
    fn reference_57dda98000b44f7c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_57dda98000b44f7c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4c86d0a483896bdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4C86D0A483896BDC,
        GROUP_NAME,
        "count_pcre_a_w_z_4c86d0a483896bdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4c86d0a483896bdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4c86d0a483896bdc)]
    fn native_4c86d0a483896bdc(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4c86d0a483896bdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c86d0a483896bdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4C86D0A483896BDC, GROUP_NAME, "count_rust_a_w_z_4c86d0a483896bdc")]
    #[bench::empty(args = (0usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c86d0a483896bdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c86d0a483896bdc)]
    fn rust_4c86d0a483896bdc(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c86d0a483896bdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c86d0a483896bdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C86D0A483896BDC,
        GROUP_NAME,
        "count_rust_a_w_z_4c86d0a483896bdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c86d0a483896bdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c86d0a483896bdc)]
    fn reference_4c86d0a483896bdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c86d0a483896bdc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5e3f7e88511e89ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5E3F7E88511E89AB,
        GROUP_NAME,
        "count_pcre_pattern_5e3f7e88511e89ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::space_run(args = (8usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::alternating(args = (10usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5e3f7e88511e89ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5e3f7e88511e89ab)]
    fn native_5e3f7e88511e89ab(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5e3f7e88511e89ab"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5e3f7e88511e89ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5E3F7E88511E89AB,
        GROUP_NAME,
        "count_rust_pattern_5e3f7e88511e89ab"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5e3f7e88511e89ab)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5e3f7e88511e89ab)]
    fn rust_5e3f7e88511e89ab(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5e3f7e88511e89ab"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5e3f7e88511e89ab(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5E3F7E88511E89AB,
        GROUP_NAME,
        "count_rust_pattern_5e3f7e88511e89ab"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5e3f7e88511e89ab)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5e3f7e88511e89ab)]
    fn reference_5e3f7e88511e89ab(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5e3f7e88511e89ab"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f75dfe7666612724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F75DFE7666612724,
        GROUP_NAME,
        "count_pcre_pattern_f75dfe7666612724"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f75dfe7666612724)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f75dfe7666612724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f75dfe7666612724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f75dfe7666612724)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f75dfe7666612724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f75dfe7666612724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f75dfe7666612724)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f75dfe7666612724)]
    #[bench::space_run(args = (8usize), setup = setup_native_f75dfe7666612724)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f75dfe7666612724)]
    #[bench::alternating(args = (10usize), setup = setup_native_f75dfe7666612724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f75dfe7666612724)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f75dfe7666612724)]
    fn native_f75dfe7666612724(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f75dfe7666612724"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f75dfe7666612724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F75DFE7666612724,
        GROUP_NAME,
        "count_rust_pattern_f75dfe7666612724"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f75dfe7666612724)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f75dfe7666612724)]
    fn rust_f75dfe7666612724(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f75dfe7666612724"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f75dfe7666612724(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F75DFE7666612724,
        GROUP_NAME,
        "count_rust_pattern_f75dfe7666612724"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f75dfe7666612724)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f75dfe7666612724)]
    fn reference_f75dfe7666612724(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f75dfe7666612724"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2ba08a39e13aae55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2BA08A39E13AAE55, GROUP_NAME, "count_pcre_n_n_2ba08a39e13aae55")]
    #[bench::empty(args = (0usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::space_run(args = (8usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::alternating(args = (10usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2ba08a39e13aae55)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2ba08a39e13aae55)]
    fn native_2ba08a39e13aae55(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2ba08a39e13aae55"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2ba08a39e13aae55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2BA08A39E13AAE55, GROUP_NAME, "count_rust_n_n_2ba08a39e13aae55")]
    #[bench::empty(args = (0usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2ba08a39e13aae55)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2ba08a39e13aae55)]
    fn rust_2ba08a39e13aae55(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2ba08a39e13aae55"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2ba08a39e13aae55(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BA08A39E13AAE55,
        GROUP_NAME,
        "count_rust_n_n_2ba08a39e13aae55"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2ba08a39e13aae55)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2ba08a39e13aae55)]
    fn reference_2ba08a39e13aae55(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2ba08a39e13aae55"
        );
        std::hint::black_box(result)
    }
    fn setup_native_23b4724878afbba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_23B4724878AFBBA9,
        GROUP_NAME,
        "count_pcre_pattern_23b4724878afbba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_23b4724878afbba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_23b4724878afbba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_23b4724878afbba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_23b4724878afbba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_23b4724878afbba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_23b4724878afbba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_23b4724878afbba9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_23b4724878afbba9)]
    #[bench::space_run(args = (8usize), setup = setup_native_23b4724878afbba9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_23b4724878afbba9)]
    #[bench::alternating(args = (10usize), setup = setup_native_23b4724878afbba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_23b4724878afbba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_23b4724878afbba9)]
    fn native_23b4724878afbba9(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_23b4724878afbba9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23b4724878afbba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23B4724878AFBBA9,
        GROUP_NAME,
        "count_rust_pattern_23b4724878afbba9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23b4724878afbba9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23b4724878afbba9)]
    fn rust_23b4724878afbba9(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23b4724878afbba9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23b4724878afbba9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23B4724878AFBBA9,
        GROUP_NAME,
        "count_rust_pattern_23b4724878afbba9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23b4724878afbba9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23b4724878afbba9)]
    fn reference_23b4724878afbba9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23b4724878afbba9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e4c64bcba621d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3E4C64BCBA621D2B, GROUP_NAME, "count_pcre_n_3e4c64bcba621d2b")]
    #[bench::empty(args = (0usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e4c64bcba621d2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e4c64bcba621d2b)]
    fn native_3e4c64bcba621d2b(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e4c64bcba621d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e4c64bcba621d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3E4C64BCBA621D2B, GROUP_NAME, "count_rust_n_3e4c64bcba621d2b")]
    #[bench::empty(args = (0usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e4c64bcba621d2b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e4c64bcba621d2b)]
    fn rust_3e4c64bcba621d2b(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e4c64bcba621d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e4c64bcba621d2b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E4C64BCBA621D2B,
        GROUP_NAME,
        "count_rust_n_3e4c64bcba621d2b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e4c64bcba621d2b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e4c64bcba621d2b)]
    fn reference_3e4c64bcba621d2b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e4c64bcba621d2b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06f70d5b6d4a30b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_06F70D5B6D4A30B5, GROUP_NAME, "count_pcre_s_06f70d5b6d4a30b5")]
    #[bench::empty(args = (0usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06f70d5b6d4a30b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06f70d5b6d4a30b5)]
    fn native_06f70d5b6d4a30b5(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06f70d5b6d4a30b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06f70d5b6d4a30b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06F70D5B6D4A30B5, GROUP_NAME, "count_rust_s_06f70d5b6d4a30b5")]
    #[bench::empty(args = (0usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06f70d5b6d4a30b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06f70d5b6d4a30b5)]
    fn rust_06f70d5b6d4a30b5(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06f70d5b6d4a30b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06f70d5b6d4a30b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06F70D5B6D4A30B5,
        GROUP_NAME,
        "count_rust_s_06f70d5b6d4a30b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06f70d5b6d4a30b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06f70d5b6d4a30b5)]
    fn reference_06f70d5b6d4a30b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06f70d5b6d4a30b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f05555baad3f33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F05555BAAD3F33A,
        GROUP_NAME,
        "count_pcre_0_9_w_w_6f05555baad3f33a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f05555baad3f33a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f05555baad3f33a)]
    fn native_6f05555baad3f33a(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f05555baad3f33a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f05555baad3f33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6F05555BAAD3F33A,
        GROUP_NAME,
        "count_rust_0_9_w_w_6f05555baad3f33a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f05555baad3f33a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f05555baad3f33a)]
    fn rust_6f05555baad3f33a(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f05555baad3f33a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f05555baad3f33a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F05555BAAD3F33A,
        GROUP_NAME,
        "count_rust_0_9_w_w_6f05555baad3f33a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f05555baad3f33a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f05555baad3f33a)]
    fn reference_6f05555baad3f33a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f05555baad3f33a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c2ad847b3df9b02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C2AD847B3DF9B02,
        GROUP_NAME,
        "count_pcre_0_9_s_smhdw_8c2ad847b3df9b02"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c2ad847b3df9b02)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c2ad847b3df9b02)]
    fn native_8c2ad847b3df9b02(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c2ad847b3df9b02"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c2ad847b3df9b02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C2AD847B3DF9B02,
        GROUP_NAME,
        "count_rust_0_9_s_smhdw_8c2ad847b3df9b02"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c2ad847b3df9b02)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c2ad847b3df9b02)]
    fn rust_8c2ad847b3df9b02(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c2ad847b3df9b02"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c2ad847b3df9b02(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C2AD847B3DF9B02,
        GROUP_NAME,
        "count_rust_0_9_s_smhdw_8c2ad847b3df9b02"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c2ad847b3df9b02)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c2ad847b3df9b02)]
    fn reference_8c2ad847b3df9b02(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c2ad847b3df9b02"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8c68cb08de2e2f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8C68CB08DE2E2F52,
        GROUP_NAME,
        "count_pcre_0_9_s_sd_8c68cb08de2e2f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::space_run(args = (8usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::alternating(args = (10usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8c68cb08de2e2f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8c68cb08de2e2f52)]
    fn native_8c68cb08de2e2f52(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8c68cb08de2e2f52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8c68cb08de2e2f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8C68CB08DE2E2F52,
        GROUP_NAME,
        "count_rust_0_9_s_sd_8c68cb08de2e2f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8c68cb08de2e2f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8c68cb08de2e2f52)]
    fn rust_8c68cb08de2e2f52(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8c68cb08de2e2f52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8c68cb08de2e2f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8C68CB08DE2E2F52,
        GROUP_NAME,
        "count_rust_0_9_s_sd_8c68cb08de2e2f52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8c68cb08de2e2f52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8c68cb08de2e2f52)]
    fn reference_8c68cb08de2e2f52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8c68cb08de2e2f52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5b1062f48cff58b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5B1062F48CFF58B2,
        GROUP_NAME,
        "count_pcre_0_9_s_kmgt_5b1062f48cff58b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5b1062f48cff58b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5b1062f48cff58b2)]
    fn native_5b1062f48cff58b2(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5b1062f48cff58b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b1062f48cff58b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5B1062F48CFF58B2,
        GROUP_NAME,
        "count_rust_0_9_s_kmgt_5b1062f48cff58b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b1062f48cff58b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b1062f48cff58b2)]
    fn rust_5b1062f48cff58b2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b1062f48cff58b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b1062f48cff58b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B1062F48CFF58B2,
        GROUP_NAME,
        "count_rust_0_9_s_kmgt_5b1062f48cff58b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b1062f48cff58b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b1062f48cff58b2)]
    fn reference_5b1062f48cff58b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b1062f48cff58b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ae56d882385e443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AE56D882385E443,
        GROUP_NAME,
        "count_pcre_0_9a_f_r_4ae56d882385e443"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ae56d882385e443)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ae56d882385e443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ae56d882385e443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ae56d882385e443)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ae56d882385e443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ae56d882385e443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ae56d882385e443)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ae56d882385e443)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ae56d882385e443)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ae56d882385e443)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ae56d882385e443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ae56d882385e443)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ae56d882385e443)]
    fn native_4ae56d882385e443(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ae56d882385e443"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ae56d882385e443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AE56D882385E443,
        GROUP_NAME,
        "count_rust_0_9a_f_r_4ae56d882385e443"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ae56d882385e443)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ae56d882385e443)]
    fn rust_4ae56d882385e443(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ae56d882385e443"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ae56d882385e443(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AE56D882385E443,
        GROUP_NAME,
        "count_rust_0_9a_f_r_4ae56d882385e443"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ae56d882385e443)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ae56d882385e443)]
    fn reference_4ae56d882385e443(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ae56d882385e443"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6cd1144c9398614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6CD1144C9398614,
        GROUP_NAME,
        "count_pcre_a_z_0_9_b6cd1144c9398614"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6cd1144c9398614)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6cd1144c9398614)]
    fn native_b6cd1144c9398614(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6cd1144c9398614"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6cd1144c9398614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6CD1144C9398614,
        GROUP_NAME,
        "count_rust_a_z_0_9_b6cd1144c9398614"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6cd1144c9398614)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6cd1144c9398614)]
    fn rust_b6cd1144c9398614(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6cd1144c9398614"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6cd1144c9398614(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6CD1144C9398614,
        GROUP_NAME,
        "count_rust_a_z_0_9_b6cd1144c9398614"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6cd1144c9398614)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6cd1144c9398614)]
    fn reference_b6cd1144c9398614(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6cd1144c9398614"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afcc963a0e86c40e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFCC963A0E86C40E,
        GROUP_NAME,
        "count_pcre_a_z_d_afcc963a0e86c40e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::space_run(args = (8usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::alternating(args = (10usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afcc963a0e86c40e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afcc963a0e86c40e)]
    fn native_afcc963a0e86c40e(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afcc963a0e86c40e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afcc963a0e86c40e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AFCC963A0E86C40E, GROUP_NAME, "count_rust_a_z_d_afcc963a0e86c40e")]
    #[bench::empty(args = (0usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afcc963a0e86c40e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afcc963a0e86c40e)]
    fn rust_afcc963a0e86c40e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afcc963a0e86c40e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afcc963a0e86c40e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFCC963A0E86C40E,
        GROUP_NAME,
        "count_rust_a_z_d_afcc963a0e86c40e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afcc963a0e86c40e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afcc963a0e86c40e)]
    fn reference_afcc963a0e86c40e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afcc963a0e86c40e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b32b013e211a75be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B32B013E211A75BE,
        GROUP_NAME,
        "count_pcre_alnum_0_9_b32b013e211a75be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b32b013e211a75be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b32b013e211a75be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b32b013e211a75be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b32b013e211a75be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b32b013e211a75be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b32b013e211a75be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b32b013e211a75be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b32b013e211a75be)]
    #[bench::space_run(args = (8usize), setup = setup_native_b32b013e211a75be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b32b013e211a75be)]
    #[bench::alternating(args = (10usize), setup = setup_native_b32b013e211a75be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b32b013e211a75be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b32b013e211a75be)]
    fn native_b32b013e211a75be(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b32b013e211a75be"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b32b013e211a75be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B32B013E211A75BE,
        GROUP_NAME,
        "count_rust_alnum_0_9_b32b013e211a75be"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b32b013e211a75be)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b32b013e211a75be)]
    fn rust_b32b013e211a75be(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b32b013e211a75be"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b32b013e211a75be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B32B013E211A75BE,
        GROUP_NAME,
        "count_rust_alnum_0_9_b32b013e211a75be"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b32b013e211a75be)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b32b013e211a75be)]
    fn reference_b32b013e211a75be(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b32b013e211a75be"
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
                criterion::BenchmarkId::new(NATIVE_968FF42AECA4FA32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_968ff42aeca4fa32(regime);
                    bencher.iter(|| native_968ff42aeca4fa32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_968FF42AECA4FA32.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_968ff42aeca4fa32(regime);
                    bencher.iter(|| rust_968ff42aeca4fa32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_968FF42AECA4FA32.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_968ff42aeca4fa32(regime);
                    bencher.iter(|| reference_968ff42aeca4fa32(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78CD9753C0356B4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78cd9753c0356b4c(regime);
                    bencher.iter(|| native_78cd9753c0356b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78CD9753C0356B4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78cd9753c0356b4c(regime);
                    bencher.iter(|| rust_78cd9753c0356b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78CD9753C0356B4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78cd9753c0356b4c(regime);
                    bencher.iter(|| reference_78cd9753c0356b4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F44FEA983400DCBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f44fea983400dcbc(regime);
                    bencher.iter(|| native_f44fea983400dcbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F44FEA983400DCBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f44fea983400dcbc(regime);
                    bencher.iter(|| rust_f44fea983400dcbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F44FEA983400DCBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f44fea983400dcbc(regime);
                    bencher.iter(|| reference_f44fea983400dcbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA5871EC69293A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea5871ec69293a37(regime);
                    bencher.iter(|| native_ea5871ec69293a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA5871EC69293A37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea5871ec69293a37(regime);
                    bencher.iter(|| rust_ea5871ec69293a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA5871EC69293A37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea5871ec69293a37(regime);
                    bencher.iter(|| reference_ea5871ec69293a37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C21C623DEE7AC55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c21c623dee7ac55(regime);
                    bencher.iter(|| native_0c21c623dee7ac55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C21C623DEE7AC55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c21c623dee7ac55(regime);
                    bencher.iter(|| rust_0c21c623dee7ac55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C21C623DEE7AC55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c21c623dee7ac55(regime);
                    bencher.iter(|| reference_0c21c623dee7ac55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE6510C879877199.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae6510c879877199(regime);
                    bencher.iter(|| native_ae6510c879877199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE6510C879877199.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae6510c879877199(regime);
                    bencher.iter(|| rust_ae6510c879877199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE6510C879877199.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae6510c879877199(regime);
                    bencher.iter(|| reference_ae6510c879877199(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C319CE475C15BE08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c319ce475c15be08(regime);
                    bencher.iter(|| native_c319ce475c15be08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C319CE475C15BE08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c319ce475c15be08(regime);
                    bencher.iter(|| rust_c319ce475c15be08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C319CE475C15BE08.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c319ce475c15be08(regime);
                    bencher.iter(|| reference_c319ce475c15be08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_27773F44EC7A94C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_27773f44ec7a94c7(regime);
                    bencher.iter(|| rust_27773f44ec7a94c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_27773F44EC7A94C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_27773f44ec7a94c7(regime);
                    bencher.iter(|| reference_27773f44ec7a94c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_712595660DD39317.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_712595660dd39317(regime);
                    bencher.iter(|| rust_712595660dd39317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_712595660DD39317.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_712595660dd39317(regime);
                    bencher.iter(|| reference_712595660dd39317(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7A05F5AD01C3627.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7a05f5ad01c3627(regime);
                    bencher.iter(|| rust_b7a05f5ad01c3627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7A05F5AD01C3627.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7a05f5ad01c3627(regime);
                    bencher.iter(|| reference_b7a05f5ad01c3627(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A4CFF2A259BD49E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a4cff2a259bd49e(regime);
                    bencher.iter(|| rust_6a4cff2a259bd49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A4CFF2A259BD49E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a4cff2a259bd49e(regime);
                    bencher.iter(|| reference_6a4cff2a259bd49e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3A9912651F6CD1A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3a9912651f6cd1a8(regime);
                    bencher.iter(|| native_3a9912651f6cd1a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3A9912651F6CD1A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3a9912651f6cd1a8(regime);
                    bencher.iter(|| rust_3a9912651f6cd1a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3A9912651F6CD1A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3a9912651f6cd1a8(regime);
                    bencher.iter(|| reference_3a9912651f6cd1a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_455212F0519A472F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_455212f0519a472f(regime);
                    bencher.iter(|| native_455212f0519a472f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_455212F0519A472F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_455212f0519a472f(regime);
                    bencher.iter(|| rust_455212f0519a472f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_455212F0519A472F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_455212f0519a472f(regime);
                    bencher.iter(|| reference_455212f0519a472f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_063CEB8DD2FE7302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_063ceb8dd2fe7302(regime);
                    bencher.iter(|| native_063ceb8dd2fe7302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_063CEB8DD2FE7302.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_063ceb8dd2fe7302(regime);
                    bencher.iter(|| rust_063ceb8dd2fe7302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_063CEB8DD2FE7302.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_063ceb8dd2fe7302(regime);
                    bencher.iter(|| reference_063ceb8dd2fe7302(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_495F74F2B94D7FDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_495f74f2b94d7fde(regime);
                    bencher.iter(|| native_495f74f2b94d7fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_495F74F2B94D7FDE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_495f74f2b94d7fde(regime);
                    bencher.iter(|| rust_495f74f2b94d7fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_495F74F2B94D7FDE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_495f74f2b94d7fde(regime);
                    bencher.iter(|| reference_495f74f2b94d7fde(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35EDC4DE26A21D88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35edc4de26a21d88(regime);
                    bencher.iter(|| native_35edc4de26a21d88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35EDC4DE26A21D88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35edc4de26a21d88(regime);
                    bencher.iter(|| rust_35edc4de26a21d88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35EDC4DE26A21D88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35edc4de26a21d88(regime);
                    bencher.iter(|| reference_35edc4de26a21d88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57DDA98000B44F7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57dda98000b44f7c(regime);
                    bencher.iter(|| native_57dda98000b44f7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_57DDA98000B44F7C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_57dda98000b44f7c(regime);
                    bencher.iter(|| rust_57dda98000b44f7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_57DDA98000B44F7C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_57dda98000b44f7c(regime);
                    bencher.iter(|| reference_57dda98000b44f7c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4C86D0A483896BDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4c86d0a483896bdc(regime);
                    bencher.iter(|| native_4c86d0a483896bdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C86D0A483896BDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c86d0a483896bdc(regime);
                    bencher.iter(|| rust_4c86d0a483896bdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C86D0A483896BDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c86d0a483896bdc(regime);
                    bencher.iter(|| reference_4c86d0a483896bdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5E3F7E88511E89AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5e3f7e88511e89ab(regime);
                    bencher.iter(|| native_5e3f7e88511e89ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5E3F7E88511E89AB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5e3f7e88511e89ab(regime);
                    bencher.iter(|| rust_5e3f7e88511e89ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5E3F7E88511E89AB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5e3f7e88511e89ab(regime);
                    bencher.iter(|| reference_5e3f7e88511e89ab(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F75DFE7666612724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f75dfe7666612724(regime);
                    bencher.iter(|| native_f75dfe7666612724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F75DFE7666612724.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f75dfe7666612724(regime);
                    bencher.iter(|| rust_f75dfe7666612724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F75DFE7666612724.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f75dfe7666612724(regime);
                    bencher.iter(|| reference_f75dfe7666612724(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BA08A39E13AAE55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2ba08a39e13aae55(regime);
                    bencher.iter(|| native_2ba08a39e13aae55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BA08A39E13AAE55.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2ba08a39e13aae55(regime);
                    bencher.iter(|| rust_2ba08a39e13aae55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BA08A39E13AAE55.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2ba08a39e13aae55(regime);
                    bencher.iter(|| reference_2ba08a39e13aae55(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_23B4724878AFBBA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_23b4724878afbba9(regime);
                    bencher.iter(|| native_23b4724878afbba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23B4724878AFBBA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23b4724878afbba9(regime);
                    bencher.iter(|| rust_23b4724878afbba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23B4724878AFBBA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23b4724878afbba9(regime);
                    bencher.iter(|| reference_23b4724878afbba9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E4C64BCBA621D2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e4c64bcba621d2b(regime);
                    bencher.iter(|| native_3e4c64bcba621d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E4C64BCBA621D2B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e4c64bcba621d2b(regime);
                    bencher.iter(|| rust_3e4c64bcba621d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E4C64BCBA621D2B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e4c64bcba621d2b(regime);
                    bencher.iter(|| reference_3e4c64bcba621d2b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06F70D5B6D4A30B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06f70d5b6d4a30b5(regime);
                    bencher.iter(|| native_06f70d5b6d4a30b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06F70D5B6D4A30B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06f70d5b6d4a30b5(regime);
                    bencher.iter(|| rust_06f70d5b6d4a30b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06F70D5B6D4A30B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06f70d5b6d4a30b5(regime);
                    bencher.iter(|| reference_06f70d5b6d4a30b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F05555BAAD3F33A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f05555baad3f33a(regime);
                    bencher.iter(|| native_6f05555baad3f33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F05555BAAD3F33A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f05555baad3f33a(regime);
                    bencher.iter(|| rust_6f05555baad3f33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F05555BAAD3F33A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f05555baad3f33a(regime);
                    bencher.iter(|| reference_6f05555baad3f33a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C2AD847B3DF9B02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c2ad847b3df9b02(regime);
                    bencher.iter(|| native_8c2ad847b3df9b02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C2AD847B3DF9B02.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c2ad847b3df9b02(regime);
                    bencher.iter(|| rust_8c2ad847b3df9b02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C2AD847B3DF9B02.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c2ad847b3df9b02(regime);
                    bencher.iter(|| reference_8c2ad847b3df9b02(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8C68CB08DE2E2F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8c68cb08de2e2f52(regime);
                    bencher.iter(|| native_8c68cb08de2e2f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8C68CB08DE2E2F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8c68cb08de2e2f52(regime);
                    bencher.iter(|| rust_8c68cb08de2e2f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8C68CB08DE2E2F52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8c68cb08de2e2f52(regime);
                    bencher.iter(|| reference_8c68cb08de2e2f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5B1062F48CFF58B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5b1062f48cff58b2(regime);
                    bencher.iter(|| native_5b1062f48cff58b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B1062F48CFF58B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b1062f48cff58b2(regime);
                    bencher.iter(|| rust_5b1062f48cff58b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B1062F48CFF58B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b1062f48cff58b2(regime);
                    bencher.iter(|| reference_5b1062f48cff58b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AE56D882385E443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ae56d882385e443(regime);
                    bencher.iter(|| native_4ae56d882385e443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AE56D882385E443.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ae56d882385e443(regime);
                    bencher.iter(|| rust_4ae56d882385e443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AE56D882385E443.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ae56d882385e443(regime);
                    bencher.iter(|| reference_4ae56d882385e443(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6CD1144C9398614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6cd1144c9398614(regime);
                    bencher.iter(|| native_b6cd1144c9398614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6CD1144C9398614.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6cd1144c9398614(regime);
                    bencher.iter(|| rust_b6cd1144c9398614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6CD1144C9398614.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6cd1144c9398614(regime);
                    bencher.iter(|| reference_b6cd1144c9398614(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFCC963A0E86C40E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afcc963a0e86c40e(regime);
                    bencher.iter(|| native_afcc963a0e86c40e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFCC963A0E86C40E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afcc963a0e86c40e(regime);
                    bencher.iter(|| rust_afcc963a0e86c40e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFCC963A0E86C40E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afcc963a0e86c40e(regime);
                    bencher.iter(|| reference_afcc963a0e86c40e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B32B013E211A75BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b32b013e211a75be(regime);
                    bencher.iter(|| native_b32b013e211a75be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B32B013E211A75BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b32b013e211a75be(regime);
                    bencher.iter(|| rust_b32b013e211a75be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B32B013E211A75BE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b32b013e211a75be(regime);
                    bencher.iter(|| reference_b32b013e211a75be(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_968FF42AECA4FA32 , RUST_968FF42AECA4FA32 , REFERENCE_968FF42AECA4FA32 , NATIVE_78CD9753C0356B4C , RUST_78CD9753C0356B4C , REFERENCE_78CD9753C0356B4C , NATIVE_F44FEA983400DCBC , RUST_F44FEA983400DCBC , REFERENCE_F44FEA983400DCBC , NATIVE_EA5871EC69293A37 , RUST_EA5871EC69293A37 , REFERENCE_EA5871EC69293A37 , NATIVE_0C21C623DEE7AC55 , RUST_0C21C623DEE7AC55 , REFERENCE_0C21C623DEE7AC55 , NATIVE_AE6510C879877199 , RUST_AE6510C879877199 , REFERENCE_AE6510C879877199 , NATIVE_C319CE475C15BE08 , RUST_C319CE475C15BE08 , REFERENCE_C319CE475C15BE08 , RUST_27773F44EC7A94C7 , REFERENCE_27773F44EC7A94C7 , RUST_712595660DD39317 , REFERENCE_712595660DD39317 , RUST_B7A05F5AD01C3627 , REFERENCE_B7A05F5AD01C3627 , RUST_6A4CFF2A259BD49E , REFERENCE_6A4CFF2A259BD49E , NATIVE_3A9912651F6CD1A8 , RUST_3A9912651F6CD1A8 , REFERENCE_3A9912651F6CD1A8 , NATIVE_455212F0519A472F , RUST_455212F0519A472F , REFERENCE_455212F0519A472F , NATIVE_063CEB8DD2FE7302 , RUST_063CEB8DD2FE7302 , REFERENCE_063CEB8DD2FE7302 , NATIVE_495F74F2B94D7FDE , RUST_495F74F2B94D7FDE , REFERENCE_495F74F2B94D7FDE , NATIVE_35EDC4DE26A21D88 , RUST_35EDC4DE26A21D88 , REFERENCE_35EDC4DE26A21D88 , NATIVE_57DDA98000B44F7C , RUST_57DDA98000B44F7C , REFERENCE_57DDA98000B44F7C , NATIVE_4C86D0A483896BDC , RUST_4C86D0A483896BDC , REFERENCE_4C86D0A483896BDC , NATIVE_5E3F7E88511E89AB , RUST_5E3F7E88511E89AB , REFERENCE_5E3F7E88511E89AB , NATIVE_F75DFE7666612724 , RUST_F75DFE7666612724 , REFERENCE_F75DFE7666612724 , NATIVE_2BA08A39E13AAE55 , RUST_2BA08A39E13AAE55 , REFERENCE_2BA08A39E13AAE55 , NATIVE_23B4724878AFBBA9 , RUST_23B4724878AFBBA9 , REFERENCE_23B4724878AFBBA9 , NATIVE_3E4C64BCBA621D2B , RUST_3E4C64BCBA621D2B , REFERENCE_3E4C64BCBA621D2B , NATIVE_06F70D5B6D4A30B5 , RUST_06F70D5B6D4A30B5 , REFERENCE_06F70D5B6D4A30B5 , NATIVE_6F05555BAAD3F33A , RUST_6F05555BAAD3F33A , REFERENCE_6F05555BAAD3F33A , NATIVE_8C2AD847B3DF9B02 , RUST_8C2AD847B3DF9B02 , REFERENCE_8C2AD847B3DF9B02 , NATIVE_8C68CB08DE2E2F52 , RUST_8C68CB08DE2E2F52 , REFERENCE_8C68CB08DE2E2F52 , NATIVE_5B1062F48CFF58B2 , RUST_5B1062F48CFF58B2 , REFERENCE_5B1062F48CFF58B2 , NATIVE_4AE56D882385E443 , RUST_4AE56D882385E443 , REFERENCE_4AE56D882385E443 , NATIVE_B6CD1144C9398614 , RUST_B6CD1144C9398614 , REFERENCE_B6CD1144C9398614 , NATIVE_AFCC963A0E86C40E , RUST_AFCC963A0E86C40E , REFERENCE_AFCC963A0E86C40E , NATIVE_B32B013E211A75BE , RUST_B32B013E211A75BE , REFERENCE_B32B013E211A75BE] , } , } ,);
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
