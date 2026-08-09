//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_000";
regexity::regex!(
    Native0,
    "(\"(?:[^\"\\\\]+|\\\\.)*+(?:\"|\\\\?$))",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "(\"(?:[^\"\\\\]+|\\\\.)*+(?:\"|\\\\?$))",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?P<imports>(?:^use [^;{]+;$\\n?)+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "(?P<imports>(?:^use [^;{]+;$\\n?)+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "((?:\\d+_)+\\d+)$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "((?:\\d+_)+\\d+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "([^/]+\\.php)([?/].*?)?$", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "([^/]+\\.php)([?/].*?)?$", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "((?:[^\\\\]|^)(?:\\\\{2})*)\\\\u(?:([\\da-fA-F]{4})|\\{([\\da-fA-F]{1,6})\\})",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "((?:[^\\\\]|^)(?:\\\\{2})*)\\\\u(?:([\\da-fA-F]{4})|\\{([\\da-fA-F]{1,6})\\})",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "(?P<name>[a-z-0-9]+)=(?P<value>\"[^\"]+\"|(?:[^\\s;]+|$))(?:\\s+;)?",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "(?P<name>[a-z-0-9]+)=(?P<value>\"[^\"]+\"|(?:[^\\s;]+|$))(?:\\s+;)?",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(\\w+)Controller(?:::(?:\\w+)Action)?$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(\\w+)Controller(?:::(?:\\w+)Action)?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "(?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "(?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(^|\\s|,)application\\/([\\w!#\\$&-\\^\\.\\+]+\\+)?json(\\+oembed)?($|\\s|;|,)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(^|\\s|,)application\\/([\\w!#\\$&-\\^\\.\\+]+\\+)?json(\\+oembed)?($|\\s|;|,)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(^|/)(pip|python)(?:[23](?:\\.\\d{1,2})?)?$",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(^|/)(pip|python)(?:[23](?:\\.\\d{1,2})?)?$",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "(Z|[+-]\\d{2}(:\\d{2})?)$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "(Z|[+-]\\d{2}(:\\d{2})?)$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^([a-z][0-9a-zA-Z\\-]*)((\\.[a-zA-Z0-9\\x{00A0}-\\x{FFFF}\\-_]+)+)$",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^([a-z][0-9a-zA-Z\\-]*)((\\.[a-zA-Z0-9\\x{00A0}-\\x{FFFF}\\-_]+)+)$",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "^([0-9]+\\-)([0-9]+)(\\-(.*))?\\.jpg$",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "^([0-9]+\\-)([0-9]+)(\\-(.*))?\\.jpg$",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^([\\w-]+(\\.[\\w\\s-]+|\\(.*\\))*)\\s+AS\\s*([\\w-]+)$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^([\\w-]+(\\.[\\w\\s-]+|\\(.*\\))*)\\s+AS\\s*([\\w-]+)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\A(\\w+@\\w+(\\.\\w+)*):(.*)\\z", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\A(\\w+@\\w+(\\.\\w+)*):(.*)\\z", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(\\(+[^)]+\\))(\\(+/:[^)]+\\))*$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^(\\(+[^)]+\\))(\\(+/:[^)]+\\))*$", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "^(\\d{4}\\/\\d{2}\\/\\d{2}\\s(\\d{2}:){2}\\d{2}\\|)\\s(.*)$",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "^(\\d{4}\\/\\d{2}\\/\\d{2}\\s(\\d{2}:){2}\\d{2}\\|)\\s(.*)$",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^(?<time>[^ ]*\\s*[^ ]* [^ ]*) (?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^(?<time>[^ ]*\\s*[^ ]* [^ ]*) (?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\A((::)?[a-z]\\w*)(::[a-z]\\w*)*\\z",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\A((::)?[a-z]\\w*)(::[a-z]\\w*)*\\z",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^((::)?[a-z]\\w*)(::[a-z]\\w*)*$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^((::)?[a-z]\\w*)(::[a-z]\\w*)*$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^((\"[^\"]*\"|[^\"<]*)? *<[^>]*>).*",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^((\"[^\"]*\"|[^\"<]*)? *<[^>]*>).*",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\A(?<table>(?:\\w+\\.)?\\w+)\\.(?<column>\\w+)\\z",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\A(?<table>(?:\\w+\\.)?\\w+)\\.(?<column>\\w+)\\z",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(-?\\d+(?:\\.\\d+)?)\\s*\\/\\s*(-?\\d+(?:\\.\\d+)?)$",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(-?\\d+(?:\\.\\d+)?)\\s*\\/\\s*(-?\\d+(?:\\.\\d+)?)$",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(\\[[a-fA-F0-9:.]+])(:\\d+)?\\z", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(\\[[a-fA-F0-9:.]+])(:\\d+)?\\z", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "^(A\\d+ (?:[A-Z]+ )+)(.+)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "^(A\\d+ (?:[A-Z]+ )+)(.+)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "^(<\\s*)(/\\s*)?([a-zA-Z0-9]+\\s*)([^>]*)(>?)$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "^(<\\s*)(/\\s*)?([a-zA-Z0-9]+\\s*)([^>]*)(>?)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(\\[(?:[^\\]\\\\]+|\\\\.)*\\])\\s*",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(\\[(?:[^\\]\\\\]+|\\\\.)*\\])\\s*",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(\"(?:[^\"\\\\]+|\\\\.)*\")\\s*", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(\"(?:[^\"\\\\]+|\\\\.)*\")\\s*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^([4578])\\.(\\d)(\\.\\d+)?(\\s+PHP)?$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^([4578])\\.(\\d)(\\.\\d+)?(\\s+PHP)?$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(.+?)(_(.+))?$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(.+?)(_(.+))?$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^([a-zA-Z0-9.+#_-]+)((\\s+\\w+(=(\\w+|\"([0-9]+\\s)*[0-9]+\"))?)*)$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^([a-zA-Z0-9.+#_-]+)((\\s+\\w+(=(\\w+|\"([0-9]+\\s)*[0-9]+\"))?)*)$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^([0-9a-f]+)(?:;(?:[\\w-]*)(?:=(?:(?:[\\w-]*)*|\"(?:[^\\r\\n])*\"))?)*\\r\\n",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^([0-9a-f]+)(?:;(?:[\\w-]*)(?:=(?:(?:[\\w-]*)*|\"(?:[^\\r\\n])*\"))?)*\\r\\n",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 501usize,
        id: "840088e39960b4d1",
        pattern: "(\"(?:[^\"\\\\]+|\\\\.)*+(?:\"|\\\\?$))",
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
        index: 1397usize,
        id: "486480164c53530e",
        pattern: "(?P<imports>(?:^use [^;{]+;$\\n?)+)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Console/GeneratorCommand.php",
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
        index: 563usize,
        id: "1f4569da16f304ae",
        pattern: "((?:\\d+_)+\\d+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 2487usize,
        id: "bce70909f886dbfb",
        pattern: "([^/]+\\.php)([?/].*?)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/vars.php",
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
        index: 556usize,
        id: "fcfac6681a6f3818",
        pattern: "((?:[^\\\\]|^)(?:\\\\{2})*)\\\\u(?:([\\da-fA-F]{4})|\\{([\\da-fA-F]{1,6})\\})",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/slurp_support.rb",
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
        index: 1408usize,
        id: "7fb5c5cf3c9e8b26",
        pattern: "(?P<name>[a-z-0-9]+)=(?P<value>\"[^\"]+\"|(?:[^\\s;]+|$))(?:\\s+;)?",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Crypto/SMime.php",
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
        index: 2858usize,
        id: "d2c30e10e99827ad",
        pattern: "(\\w+)Controller(?:::(?:\\w+)Action)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Search/ControllerAction.php",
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
        index: 1326usize,
        id: "cc6fcb4047b20aff",
        pattern: "(?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_syslog.rb",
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
        index: 2977usize,
        id: "7d3131973e0a8a77",
        pattern: "(^|\\s|,)application\\/([\\w!#\\$&-\\^\\.\\+]+\\+)?json(\\+oembed)?($|\\s|;|,)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/load.php",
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
        index: 2937usize,
        id: "07d3c39823d22eed",
        pattern: "(^|/)(pip|python)(?:[23](?:\\.\\d{1,2})?)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula.rb",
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
        index: 2271usize,
        id: "711baa8434c4214e",
        pattern: "(Z|[+-]\\d{2}(:\\d{2})?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/rest-api.php",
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
        index: 9867usize,
        id: "f87c670d0d91f449",
        pattern: "^([a-z][0-9a-zA-Z\\-]*)((\\.[a-zA-Z0-9\\x{00A0}-\\x{FFFF}\\-_]+)+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/ckeditor5/src/Plugin/CKEditor5Plugin/Style.php",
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
        index: 9670usize,
        id: "e2d28bcc1f66efa7",
        pattern: "^([0-9]+\\-)([0-9]+)(\\-(.*))?\\.jpg$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Image.php",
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
        index: 9734usize,
        id: "2eac96beeedc6860",
        pattern: "^([\\w-]+(\\.[\\w\\s-]+|\\(.*\\))*)\\s+AS\\s*([\\w-]+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/IdentifierQuoter.php",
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
        index: 7042usize,
        id: "7556ff36ac382c0b",
        pattern: "\\A(\\w+@\\w+(\\.\\w+)*):(.*)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/git_url.rb",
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
        index: 9883usize,
        id: "e13ade62f6729ff2",
        pattern: "^(\\(+[^)]+\\))(\\(+/:[^)]+\\))*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/routing/mapper.rb",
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
        index: 10018usize,
        id: "9d9581ee6d38ad22",
        pattern: "^(\\d{4}\\/\\d{2}\\/\\d{2}\\s(\\d{2}:){2}\\d{2}\\|)\\s(.*)$",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_squid.c",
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
        index: 9386usize,
        id: "7d5bdbcfbb40cf3b",
        pattern: "^(?<time>[^ ]*\\s*[^ ]* [^ ]*) (?<host>[^ ]*) (?<ident>[^ :\\[]*)(?:\\[(?<pid>[0-9]+)\\])?(?:[^\\:]*\\:)? *(?<message>.*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/plugin/parser_syslog.rb",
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
        index: 6971usize,
        id: "02540aaa4c7a6566",
        pattern: "\\A((::)?[a-z]\\w*)(::[a-z]\\w*)*\\z",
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
        index: 8761usize,
        id: "b676cc04de7f15cd",
        pattern: "^((::)?[a-z]\\w*)(::[a-z]\\w*)*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/lexer2.rb",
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
        index: 8751usize,
        id: "b2010269695bed5a",
        pattern: "^((\"[^\"]*\"|[^\"<]*)? *<[^>]*>).*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 7020usize,
        id: "26bb429570ce323d",
        pattern: "\\A(?<table>(?:\\w+\\.)?\\w+)\\.(?<column>\\w+)\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/relation/query_methods.rb",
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
        index: 8830usize,
        id: "db71849d35545026",
        pattern: "^(-?\\d+(?:\\.\\d+)?)\\s*\\/\\s*(-?\\d+(?:\\.\\d+)?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/AttachmentObjectBuilder.php",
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
        index: 9935usize,
        id: "1ec81e63e7e1d8a2",
        pattern: "^(\\[[a-fA-F0-9:.]+])(:\\d+)?\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Http/Factory/UriFactory.php",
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
        index: 9530usize,
        id: "fe0c6c5e621868e0",
        pattern: "^(A\\d+ (?:[A-Z]+ )+)(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 8984usize,
        id: "2d7e64296fd8d423",
        pattern: "^(<\\s*)(/\\s*)?([a-zA-Z0-9]+\\s*)([^>]*)(>?)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 9933usize,
        id: "b7220e8e99e8cb3b",
        pattern: "^(\\[(?:[^\\]\\\\]+|\\\\.)*\\])\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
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
        index: 8736usize,
        id: "da2f272c8b1c6f9a",
        pattern: "^(\"(?:[^\"\\\\]+|\\\\.)*\")\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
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
        index: 9696usize,
        id: "b22be196868e2f4a",
        pattern: "^([4578])\\.(\\d)(\\.\\d+)?(\\s+PHP)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/FunctionLikeDocblockParser.php",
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
        index: 8932usize,
        id: "1785c9eef754e16d",
        pattern: "^(.+?)(_(.+))?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/mixin/convert_to_class_name.rb",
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
        index: 9837usize,
        id: "de74a776c1d34e13",
        pattern: "^([a-zA-Z0-9.+#_-]+)((\\s+\\w+(=(\\w+|\"([0-9]+\\s)*[0-9]+\"))?)*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/tags/highlight.rb",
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
        index: 9680usize,
        id: "7057f1dd41ab37e2",
        pattern: "^([0-9a-f]+)(?:;(?:[\\w-]*)(?:=(?:(?:[\\w-]*)*|\"(?:[^\\r\\n])*\"))?)*\\r\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Requests.php",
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
    fn setup_native_840088e39960b4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_840088E39960B4D1,
        GROUP_NAME,
        "count_pcre_pattern_840088e39960b4d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_840088e39960b4d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_840088e39960b4d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_840088e39960b4d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_840088e39960b4d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_840088e39960b4d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_840088e39960b4d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_840088e39960b4d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_840088e39960b4d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_840088e39960b4d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_840088e39960b4d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_840088e39960b4d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_840088e39960b4d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_840088e39960b4d1)]
    fn native_840088e39960b4d1(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_840088e39960b4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_840088e39960b4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_840088E39960B4D1,
        GROUP_NAME,
        "count_rust_pattern_840088e39960b4d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_840088e39960b4d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_840088e39960b4d1)]
    fn rust_840088e39960b4d1(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_840088e39960b4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_840088e39960b4d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_840088E39960B4D1,
        GROUP_NAME,
        "count_rust_pattern_840088e39960b4d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_840088e39960b4d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_840088e39960b4d1)]
    fn reference_840088e39960b4d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_840088e39960b4d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_486480164c53530e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_486480164C53530E,
        GROUP_NAME,
        "count_pcre_p_imports_use_n_486480164c53530e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_486480164c53530e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_486480164c53530e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_486480164c53530e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_486480164c53530e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_486480164c53530e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_486480164c53530e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_486480164c53530e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_486480164c53530e)]
    #[bench::space_run(args = (8usize), setup = setup_native_486480164c53530e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_486480164c53530e)]
    #[bench::alternating(args = (10usize), setup = setup_native_486480164c53530e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_486480164c53530e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_486480164c53530e)]
    fn native_486480164c53530e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_486480164c53530e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_486480164c53530e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_486480164C53530E,
        GROUP_NAME,
        "count_rust_p_imports_use_n_486480164c53530e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_486480164c53530e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_486480164c53530e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_486480164c53530e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_486480164c53530e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_486480164c53530e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_486480164c53530e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_486480164c53530e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_486480164c53530e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_486480164c53530e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_486480164c53530e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_486480164c53530e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_486480164c53530e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_486480164c53530e)]
    fn rust_486480164c53530e(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_486480164c53530e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_486480164c53530e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_486480164C53530E,
        GROUP_NAME,
        "count_rust_p_imports_use_n_486480164c53530e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_486480164c53530e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_486480164c53530e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_486480164c53530e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_486480164c53530e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_486480164c53530e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_486480164c53530e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_486480164c53530e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_486480164c53530e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_486480164c53530e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_486480164c53530e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_486480164c53530e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_486480164c53530e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_486480164c53530e)]
    fn reference_486480164c53530e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_486480164c53530e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f4569da16f304ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1F4569DA16F304AE, GROUP_NAME, "count_pcre_d_d_1f4569da16f304ae")]
    #[bench::empty(args = (0usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f4569da16f304ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f4569da16f304ae)]
    fn native_1f4569da16f304ae(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f4569da16f304ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f4569da16f304ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F4569DA16F304AE, GROUP_NAME, "count_rust_d_d_1f4569da16f304ae")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f4569da16f304ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f4569da16f304ae)]
    fn rust_1f4569da16f304ae(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f4569da16f304ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f4569da16f304ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F4569DA16F304AE,
        GROUP_NAME,
        "count_rust_d_d_1f4569da16f304ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f4569da16f304ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f4569da16f304ae)]
    fn reference_1f4569da16f304ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f4569da16f304ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bce70909f886dbfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BCE70909F886DBFB, GROUP_NAME, "count_pcre_php_bce70909f886dbfb")]
    #[bench::empty(args = (0usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::space_run(args = (8usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::alternating(args = (10usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bce70909f886dbfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bce70909f886dbfb)]
    fn native_bce70909f886dbfb(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bce70909f886dbfb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bce70909f886dbfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BCE70909F886DBFB, GROUP_NAME, "count_rust_php_bce70909f886dbfb")]
    #[bench::empty(args = (0usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bce70909f886dbfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bce70909f886dbfb)]
    fn rust_bce70909f886dbfb(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bce70909f886dbfb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bce70909f886dbfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BCE70909F886DBFB,
        GROUP_NAME,
        "count_rust_php_bce70909f886dbfb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bce70909f886dbfb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bce70909f886dbfb)]
    fn reference_bce70909f886dbfb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bce70909f886dbfb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fcfac6681a6f3818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FCFAC6681A6F3818,
        GROUP_NAME,
        "count_pcre_2_u_da_fa_fcfac6681a6f3818"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::space_run(args = (8usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::alternating(args = (10usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fcfac6681a6f3818)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fcfac6681a6f3818)]
    fn native_fcfac6681a6f3818(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fcfac6681a6f3818"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcfac6681a6f3818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FCFAC6681A6F3818,
        GROUP_NAME,
        "count_rust_2_u_da_fa_fcfac6681a6f3818"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcfac6681a6f3818)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcfac6681a6f3818)]
    fn rust_fcfac6681a6f3818(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcfac6681a6f3818"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcfac6681a6f3818(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCFAC6681A6F3818,
        GROUP_NAME,
        "count_rust_2_u_da_fa_fcfac6681a6f3818"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcfac6681a6f3818)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcfac6681a6f3818)]
    fn reference_fcfac6681a6f3818(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcfac6681a6f3818"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7fb5c5cf3c9e8b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7FB5C5CF3C9E8B26,
        GROUP_NAME,
        "count_pcre_p_name_a_z_7fb5c5cf3c9e8b26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::space_run(args = (8usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::alternating(args = (10usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7fb5c5cf3c9e8b26)]
    fn native_7fb5c5cf3c9e8b26(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7fb5c5cf3c9e8b26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7fb5c5cf3c9e8b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7FB5C5CF3C9E8B26,
        GROUP_NAME,
        "count_rust_p_name_a_z_7fb5c5cf3c9e8b26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7fb5c5cf3c9e8b26)]
    fn rust_7fb5c5cf3c9e8b26(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7fb5c5cf3c9e8b26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7fb5c5cf3c9e8b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7FB5C5CF3C9E8B26,
        GROUP_NAME,
        "count_rust_p_name_a_z_7fb5c5cf3c9e8b26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7fb5c5cf3c9e8b26)]
    fn reference_7fb5c5cf3c9e8b26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7fb5c5cf3c9e8b26"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2c30e10e99827ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2C30E10E99827AD,
        GROUP_NAME,
        "count_pcre_w_controller_w_action_d2c30e10e99827ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2c30e10e99827ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2c30e10e99827ad)]
    fn native_d2c30e10e99827ad(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2c30e10e99827ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2c30e10e99827ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2C30E10E99827AD,
        GROUP_NAME,
        "count_rust_w_controller_w_action_d2c30e10e99827ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2c30e10e99827ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2c30e10e99827ad)]
    fn rust_d2c30e10e99827ad(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2c30e10e99827ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2c30e10e99827ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2C30E10E99827AD,
        GROUP_NAME,
        "count_rust_w_controller_w_action_d2c30e10e99827ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2c30e10e99827ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2c30e10e99827ad)]
    fn reference_d2c30e10e99827ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2c30e10e99827ad"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cc6fcb4047b20aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CC6FCB4047B20AFF,
        GROUP_NAME,
        "count_pcre_host_ident_pid_0_cc6fcb4047b20aff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::space_run(args = (8usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::alternating(args = (10usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cc6fcb4047b20aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cc6fcb4047b20aff)]
    fn native_cc6fcb4047b20aff(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cc6fcb4047b20aff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc6fcb4047b20aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC6FCB4047B20AFF,
        GROUP_NAME,
        "count_rust_host_ident_pid_0_cc6fcb4047b20aff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc6fcb4047b20aff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc6fcb4047b20aff)]
    fn rust_cc6fcb4047b20aff(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc6fcb4047b20aff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc6fcb4047b20aff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC6FCB4047B20AFF,
        GROUP_NAME,
        "count_rust_host_ident_pid_0_cc6fcb4047b20aff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc6fcb4047b20aff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc6fcb4047b20aff)]
    fn reference_cc6fcb4047b20aff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc6fcb4047b20aff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d3131973e0a8a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D3131973E0A8A77,
        GROUP_NAME,
        "count_pcre_s_application_w_json_7d3131973e0a8a77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d3131973e0a8a77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d3131973e0a8a77)]
    fn native_7d3131973e0a8a77(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d3131973e0a8a77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d3131973e0a8a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D3131973E0A8A77,
        GROUP_NAME,
        "count_rust_s_application_w_json_7d3131973e0a8a77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d3131973e0a8a77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d3131973e0a8a77)]
    fn rust_7d3131973e0a8a77(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d3131973e0a8a77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d3131973e0a8a77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D3131973E0A8A77,
        GROUP_NAME,
        "count_rust_s_application_w_json_7d3131973e0a8a77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d3131973e0a8a77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d3131973e0a8a77)]
    fn reference_7d3131973e0a8a77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d3131973e0a8a77"
        );
        std::hint::black_box(result)
    }
    fn setup_native_07d3c39823d22eed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_07D3C39823D22EED,
        GROUP_NAME,
        "count_pcre_pip_python_23_d_07d3c39823d22eed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::space_run(args = (8usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::alternating(args = (10usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_07d3c39823d22eed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_07d3c39823d22eed)]
    fn native_07d3c39823d22eed(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_07d3c39823d22eed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07d3c39823d22eed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07D3C39823D22EED,
        GROUP_NAME,
        "count_rust_pip_python_23_d_07d3c39823d22eed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07d3c39823d22eed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07d3c39823d22eed)]
    fn rust_07d3c39823d22eed(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07d3c39823d22eed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07d3c39823d22eed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07D3C39823D22EED,
        GROUP_NAME,
        "count_rust_pip_python_23_d_07d3c39823d22eed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07d3c39823d22eed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07d3c39823d22eed)]
    fn reference_07d3c39823d22eed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07d3c39823d22eed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_711baa8434c4214e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_711BAA8434C4214E,
        GROUP_NAME,
        "count_pcre_z_d_2_d_711baa8434c4214e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_711baa8434c4214e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_711baa8434c4214e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_711baa8434c4214e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_711baa8434c4214e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_711baa8434c4214e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_711baa8434c4214e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_711baa8434c4214e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_711baa8434c4214e)]
    #[bench::space_run(args = (8usize), setup = setup_native_711baa8434c4214e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_711baa8434c4214e)]
    #[bench::alternating(args = (10usize), setup = setup_native_711baa8434c4214e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_711baa8434c4214e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_711baa8434c4214e)]
    fn native_711baa8434c4214e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_711baa8434c4214e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_711baa8434c4214e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_711BAA8434C4214E,
        GROUP_NAME,
        "count_rust_z_d_2_d_711baa8434c4214e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_711baa8434c4214e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_711baa8434c4214e)]
    fn rust_711baa8434c4214e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_711baa8434c4214e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_711baa8434c4214e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_711BAA8434C4214E,
        GROUP_NAME,
        "count_rust_z_d_2_d_711baa8434c4214e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_711baa8434c4214e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_711baa8434c4214e)]
    fn reference_711baa8434c4214e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_711baa8434c4214e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f87c670d0d91f449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F87C670D0D91F449,
        GROUP_NAME,
        "count_pcre_a_z_0_9a_f87c670d0d91f449"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::space_run(args = (8usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::alternating(args = (10usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f87c670d0d91f449)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f87c670d0d91f449)]
    fn native_f87c670d0d91f449(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f87c670d0d91f449"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f87c670d0d91f449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F87C670D0D91F449,
        GROUP_NAME,
        "count_rust_a_z_0_9a_f87c670d0d91f449"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f87c670d0d91f449)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f87c670d0d91f449)]
    fn rust_f87c670d0d91f449(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f87c670d0d91f449"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f87c670d0d91f449(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F87C670D0D91F449,
        GROUP_NAME,
        "count_rust_a_z_0_9a_f87c670d0d91f449"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f87c670d0d91f449)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f87c670d0d91f449)]
    fn reference_f87c670d0d91f449(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f87c670d0d91f449"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2d28bcc1f66efa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2D28BCC1F66EFA7,
        GROUP_NAME,
        "count_pcre_0_9_0_9_e2d28bcc1f66efa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2d28bcc1f66efa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2d28bcc1f66efa7)]
    fn native_e2d28bcc1f66efa7(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2d28bcc1f66efa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2d28bcc1f66efa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E2D28BCC1F66EFA7,
        GROUP_NAME,
        "count_rust_0_9_0_9_e2d28bcc1f66efa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2d28bcc1f66efa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2d28bcc1f66efa7)]
    fn rust_e2d28bcc1f66efa7(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2d28bcc1f66efa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2d28bcc1f66efa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2D28BCC1F66EFA7,
        GROUP_NAME,
        "count_rust_0_9_0_9_e2d28bcc1f66efa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2d28bcc1f66efa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2d28bcc1f66efa7)]
    fn reference_e2d28bcc1f66efa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2d28bcc1f66efa7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2eac96beeedc6860(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2EAC96BEEEDC6860,
        GROUP_NAME,
        "count_pcre_w_w_s_s_2eac96beeedc6860"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::space_run(args = (8usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::alternating(args = (10usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2eac96beeedc6860)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2eac96beeedc6860)]
    fn native_2eac96beeedc6860(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2eac96beeedc6860"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2eac96beeedc6860(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EAC96BEEEDC6860,
        GROUP_NAME,
        "count_rust_w_w_s_s_2eac96beeedc6860"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2eac96beeedc6860)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2eac96beeedc6860)]
    fn rust_2eac96beeedc6860(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2eac96beeedc6860"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2eac96beeedc6860(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EAC96BEEEDC6860,
        GROUP_NAME,
        "count_rust_w_w_s_s_2eac96beeedc6860"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2eac96beeedc6860)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2eac96beeedc6860)]
    fn reference_2eac96beeedc6860(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2eac96beeedc6860"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7556ff36ac382c0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7556FF36AC382C0B,
        GROUP_NAME,
        "count_rust_a_w_w_w_7556ff36ac382c0b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7556ff36ac382c0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7556ff36ac382c0b)]
    fn rust_7556ff36ac382c0b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7556ff36ac382c0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7556ff36ac382c0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7556FF36AC382C0B,
        GROUP_NAME,
        "count_rust_a_w_w_w_7556ff36ac382c0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7556ff36ac382c0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7556ff36ac382c0b)]
    fn reference_7556ff36ac382c0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7556ff36ac382c0b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e13ade62f6729ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E13ADE62F6729FF2,
        GROUP_NAME,
        "count_pcre_pattern_e13ade62f6729ff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e13ade62f6729ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e13ade62f6729ff2)]
    fn native_e13ade62f6729ff2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e13ade62f6729ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e13ade62f6729ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E13ADE62F6729FF2,
        GROUP_NAME,
        "count_rust_pattern_e13ade62f6729ff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e13ade62f6729ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e13ade62f6729ff2)]
    fn rust_e13ade62f6729ff2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e13ade62f6729ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e13ade62f6729ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E13ADE62F6729FF2,
        GROUP_NAME,
        "count_rust_pattern_e13ade62f6729ff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e13ade62f6729ff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e13ade62f6729ff2)]
    fn reference_e13ade62f6729ff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e13ade62f6729ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d9581ee6d38ad22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D9581EE6D38AD22,
        GROUP_NAME,
        "count_pcre_d_4_d_2_9d9581ee6d38ad22"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d9581ee6d38ad22)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d9581ee6d38ad22)]
    fn native_9d9581ee6d38ad22(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d9581ee6d38ad22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9d9581ee6d38ad22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9D9581EE6D38AD22,
        GROUP_NAME,
        "count_rust_d_4_d_2_9d9581ee6d38ad22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9d9581ee6d38ad22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9d9581ee6d38ad22)]
    fn rust_9d9581ee6d38ad22(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9d9581ee6d38ad22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9d9581ee6d38ad22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9D9581EE6D38AD22,
        GROUP_NAME,
        "count_rust_d_4_d_2_9d9581ee6d38ad22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9d9581ee6d38ad22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9d9581ee6d38ad22)]
    fn reference_9d9581ee6d38ad22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9d9581ee6d38ad22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d5bdbcfbb40cf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D5BDBCFBB40CF3B,
        GROUP_NAME,
        "count_pcre_time_s_host_ident_7d5bdbcfbb40cf3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d5bdbcfbb40cf3b)]
    fn native_7d5bdbcfbb40cf3b(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d5bdbcfbb40cf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7d5bdbcfbb40cf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7D5BDBCFBB40CF3B,
        GROUP_NAME,
        "count_rust_time_s_host_ident_7d5bdbcfbb40cf3b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7d5bdbcfbb40cf3b)]
    fn rust_7d5bdbcfbb40cf3b(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7d5bdbcfbb40cf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7d5bdbcfbb40cf3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7D5BDBCFBB40CF3B,
        GROUP_NAME,
        "count_rust_time_s_host_ident_7d5bdbcfbb40cf3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7d5bdbcfbb40cf3b)]
    fn reference_7d5bdbcfbb40cf3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7d5bdbcfbb40cf3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02540aaa4c7a6566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02540AAA4C7A6566,
        GROUP_NAME,
        "count_rust_a_a_z_w_02540aaa4c7a6566"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02540aaa4c7a6566)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02540aaa4c7a6566)]
    fn rust_02540aaa4c7a6566(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02540aaa4c7a6566"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02540aaa4c7a6566(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02540AAA4C7A6566,
        GROUP_NAME,
        "count_rust_a_a_z_w_02540aaa4c7a6566"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02540aaa4c7a6566)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02540aaa4c7a6566)]
    fn reference_02540aaa4c7a6566(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02540aaa4c7a6566"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b676cc04de7f15cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B676CC04DE7F15CD,
        GROUP_NAME,
        "count_pcre_a_z_w_a_b676cc04de7f15cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b676cc04de7f15cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b676cc04de7f15cd)]
    fn native_b676cc04de7f15cd(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b676cc04de7f15cd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b676cc04de7f15cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B676CC04DE7F15CD,
        GROUP_NAME,
        "count_rust_a_z_w_a_b676cc04de7f15cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b676cc04de7f15cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b676cc04de7f15cd)]
    fn rust_b676cc04de7f15cd(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b676cc04de7f15cd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b676cc04de7f15cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B676CC04DE7F15CD,
        GROUP_NAME,
        "count_rust_a_z_w_a_b676cc04de7f15cd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b676cc04de7f15cd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b676cc04de7f15cd)]
    fn reference_b676cc04de7f15cd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b676cc04de7f15cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2010269695bed5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2010269695BED5A,
        GROUP_NAME,
        "count_pcre_pattern_b2010269695bed5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2010269695bed5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2010269695bed5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2010269695bed5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2010269695bed5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2010269695bed5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2010269695bed5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2010269695bed5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2010269695bed5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2010269695bed5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2010269695bed5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2010269695bed5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2010269695bed5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2010269695bed5a)]
    fn native_b2010269695bed5a(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2010269695bed5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2010269695bed5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2010269695BED5A,
        GROUP_NAME,
        "count_rust_pattern_b2010269695bed5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2010269695bed5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2010269695bed5a)]
    fn rust_b2010269695bed5a(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2010269695bed5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2010269695bed5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2010269695BED5A,
        GROUP_NAME,
        "count_rust_pattern_b2010269695bed5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2010269695bed5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2010269695bed5a)]
    fn reference_b2010269695bed5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2010269695bed5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26bb429570ce323d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26BB429570CE323D,
        GROUP_NAME,
        "count_pcre_a_table_w_w_26bb429570ce323d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26bb429570ce323d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26bb429570ce323d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26bb429570ce323d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26bb429570ce323d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26bb429570ce323d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26bb429570ce323d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26bb429570ce323d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26bb429570ce323d)]
    #[bench::space_run(args = (8usize), setup = setup_native_26bb429570ce323d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26bb429570ce323d)]
    #[bench::alternating(args = (10usize), setup = setup_native_26bb429570ce323d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26bb429570ce323d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26bb429570ce323d)]
    fn native_26bb429570ce323d(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26bb429570ce323d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26bb429570ce323d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26BB429570CE323D,
        GROUP_NAME,
        "count_rust_a_table_w_w_26bb429570ce323d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26bb429570ce323d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26bb429570ce323d)]
    fn rust_26bb429570ce323d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26bb429570ce323d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26bb429570ce323d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26BB429570CE323D,
        GROUP_NAME,
        "count_rust_a_table_w_w_26bb429570ce323d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26bb429570ce323d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26bb429570ce323d)]
    fn reference_26bb429570ce323d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26bb429570ce323d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db71849d35545026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB71849D35545026,
        GROUP_NAME,
        "count_pcre_d_d_s_s_db71849d35545026"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db71849d35545026)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db71849d35545026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db71849d35545026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db71849d35545026)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db71849d35545026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db71849d35545026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db71849d35545026)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db71849d35545026)]
    #[bench::space_run(args = (8usize), setup = setup_native_db71849d35545026)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db71849d35545026)]
    #[bench::alternating(args = (10usize), setup = setup_native_db71849d35545026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db71849d35545026)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db71849d35545026)]
    fn native_db71849d35545026(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db71849d35545026"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db71849d35545026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB71849D35545026,
        GROUP_NAME,
        "count_rust_d_d_s_s_db71849d35545026"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db71849d35545026)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db71849d35545026)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db71849d35545026)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db71849d35545026)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db71849d35545026)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db71849d35545026)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db71849d35545026)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db71849d35545026)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db71849d35545026)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db71849d35545026)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db71849d35545026)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db71849d35545026)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db71849d35545026)]
    fn rust_db71849d35545026(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db71849d35545026"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db71849d35545026(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB71849D35545026,
        GROUP_NAME,
        "count_rust_d_d_s_s_db71849d35545026"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db71849d35545026)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db71849d35545026)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db71849d35545026)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db71849d35545026)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db71849d35545026)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db71849d35545026)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db71849d35545026)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db71849d35545026)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db71849d35545026)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db71849d35545026)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db71849d35545026)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db71849d35545026)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db71849d35545026)]
    fn reference_db71849d35545026(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db71849d35545026"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1ec81e63e7e1d8a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1EC81E63E7E1D8A2,
        GROUP_NAME,
        "count_pcre_a_fa_f0_9_1ec81e63e7e1d8a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1ec81e63e7e1d8a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1ec81e63e7e1d8a2)]
    fn native_1ec81e63e7e1d8a2(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1ec81e63e7e1d8a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1ec81e63e7e1d8a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1EC81E63E7E1D8A2,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_1ec81e63e7e1d8a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1ec81e63e7e1d8a2)]
    fn rust_1ec81e63e7e1d8a2(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1ec81e63e7e1d8a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1ec81e63e7e1d8a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1EC81E63E7E1D8A2,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_1ec81e63e7e1d8a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1ec81e63e7e1d8a2)]
    fn reference_1ec81e63e7e1d8a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1ec81e63e7e1d8a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe0c6c5e621868e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE0C6C5E621868E0,
        GROUP_NAME,
        "count_rust_a_d_a_z_fe0c6c5e621868e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe0c6c5e621868e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe0c6c5e621868e0)]
    fn rust_fe0c6c5e621868e0(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe0c6c5e621868e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe0c6c5e621868e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE0C6C5E621868E0,
        GROUP_NAME,
        "count_rust_a_d_a_z_fe0c6c5e621868e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe0c6c5e621868e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe0c6c5e621868e0)]
    fn reference_fe0c6c5e621868e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe0c6c5e621868e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d7e64296fd8d423(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D7E64296FD8D423,
        GROUP_NAME,
        "count_pcre_s_s_a_za_2d7e64296fd8d423"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d7e64296fd8d423)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d7e64296fd8d423)]
    fn native_2d7e64296fd8d423(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d7e64296fd8d423"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d7e64296fd8d423(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D7E64296FD8D423,
        GROUP_NAME,
        "count_rust_s_s_a_za_2d7e64296fd8d423"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d7e64296fd8d423)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d7e64296fd8d423)]
    fn rust_2d7e64296fd8d423(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d7e64296fd8d423"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d7e64296fd8d423(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D7E64296FD8D423,
        GROUP_NAME,
        "count_rust_s_s_a_za_2d7e64296fd8d423"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d7e64296fd8d423)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d7e64296fd8d423)]
    fn reference_2d7e64296fd8d423(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d7e64296fd8d423"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7220e8e99e8cb3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B7220E8E99E8CB3B, GROUP_NAME, "count_rust_s_b7220e8e99e8cb3b")]
    #[bench::empty(args = (0usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7220e8e99e8cb3b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7220e8e99e8cb3b)]
    fn rust_b7220e8e99e8cb3b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7220e8e99e8cb3b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7220e8e99e8cb3b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7220E8E99E8CB3B,
        GROUP_NAME,
        "count_rust_s_b7220e8e99e8cb3b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7220e8e99e8cb3b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7220e8e99e8cb3b)]
    fn reference_b7220e8e99e8cb3b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7220e8e99e8cb3b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da2f272c8b1c6f9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_DA2F272C8B1C6F9A, GROUP_NAME, "count_rust_s_da2f272c8b1c6f9a")]
    #[bench::empty(args = (0usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da2f272c8b1c6f9a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da2f272c8b1c6f9a)]
    fn rust_da2f272c8b1c6f9a(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da2f272c8b1c6f9a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da2f272c8b1c6f9a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA2F272C8B1C6F9A,
        GROUP_NAME,
        "count_rust_s_da2f272c8b1c6f9a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da2f272c8b1c6f9a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da2f272c8b1c6f9a)]
    fn reference_da2f272c8b1c6f9a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da2f272c8b1c6f9a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b22be196868e2f4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B22BE196868E2F4A,
        GROUP_NAME,
        "count_pcre_4578_d_d_s_b22be196868e2f4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b22be196868e2f4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b22be196868e2f4a)]
    fn native_b22be196868e2f4a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b22be196868e2f4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b22be196868e2f4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B22BE196868E2F4A,
        GROUP_NAME,
        "count_rust_4578_d_d_s_b22be196868e2f4a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b22be196868e2f4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b22be196868e2f4a)]
    fn rust_b22be196868e2f4a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b22be196868e2f4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b22be196868e2f4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B22BE196868E2F4A,
        GROUP_NAME,
        "count_rust_4578_d_d_s_b22be196868e2f4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b22be196868e2f4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b22be196868e2f4a)]
    fn reference_b22be196868e2f4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b22be196868e2f4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1785c9eef754e16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1785C9EEF754E16D,
        GROUP_NAME,
        "count_pcre_pattern_1785c9eef754e16d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::space_run(args = (8usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::alternating(args = (10usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1785c9eef754e16d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1785c9eef754e16d)]
    fn native_1785c9eef754e16d(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1785c9eef754e16d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1785c9eef754e16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1785C9EEF754E16D,
        GROUP_NAME,
        "count_rust_pattern_1785c9eef754e16d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1785c9eef754e16d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1785c9eef754e16d)]
    fn rust_1785c9eef754e16d(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1785c9eef754e16d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1785c9eef754e16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1785C9EEF754E16D,
        GROUP_NAME,
        "count_rust_pattern_1785c9eef754e16d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1785c9eef754e16d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1785c9eef754e16d)]
    fn reference_1785c9eef754e16d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1785c9eef754e16d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de74a776c1d34e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE74A776C1D34E13,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_de74a776c1d34e13"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::space_run(args = (8usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::alternating(args = (10usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de74a776c1d34e13)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de74a776c1d34e13)]
    fn native_de74a776c1d34e13(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de74a776c1d34e13"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_de74a776c1d34e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DE74A776C1D34E13,
        GROUP_NAME,
        "count_rust_a_za_z0_9_de74a776c1d34e13"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::space_run(args = (8usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::alternating(args = (10usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_de74a776c1d34e13)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_de74a776c1d34e13)]
    fn rust_de74a776c1d34e13(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_de74a776c1d34e13"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_de74a776c1d34e13(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DE74A776C1D34E13,
        GROUP_NAME,
        "count_rust_a_za_z0_9_de74a776c1d34e13"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_de74a776c1d34e13)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_de74a776c1d34e13)]
    fn reference_de74a776c1d34e13(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_de74a776c1d34e13"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7057f1dd41ab37e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7057F1DD41AB37E2,
        GROUP_NAME,
        "count_pcre_0_9a_f_w_7057f1dd41ab37e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7057f1dd41ab37e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7057f1dd41ab37e2)]
    fn native_7057f1dd41ab37e2(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7057f1dd41ab37e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7057f1dd41ab37e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7057F1DD41AB37E2,
        GROUP_NAME,
        "count_rust_0_9a_f_w_7057f1dd41ab37e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7057f1dd41ab37e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7057f1dd41ab37e2)]
    fn rust_7057f1dd41ab37e2(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7057f1dd41ab37e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7057f1dd41ab37e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7057F1DD41AB37E2,
        GROUP_NAME,
        "count_rust_0_9a_f_w_7057f1dd41ab37e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7057f1dd41ab37e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7057f1dd41ab37e2)]
    fn reference_7057f1dd41ab37e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7057f1dd41ab37e2"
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
                criterion::BenchmarkId::new(NATIVE_840088E39960B4D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_840088e39960b4d1(regime);
                    bencher.iter(|| native_840088e39960b4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_840088E39960B4D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_840088e39960b4d1(regime);
                    bencher.iter(|| rust_840088e39960b4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_840088E39960B4D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_840088e39960b4d1(regime);
                    bencher.iter(|| reference_840088e39960b4d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_486480164C53530E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_486480164c53530e(regime);
                    bencher.iter(|| native_486480164c53530e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_486480164C53530E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_486480164c53530e(regime);
                    bencher.iter(|| rust_486480164c53530e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_486480164C53530E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_486480164c53530e(regime);
                    bencher.iter(|| reference_486480164c53530e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F4569DA16F304AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f4569da16f304ae(regime);
                    bencher.iter(|| native_1f4569da16f304ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F4569DA16F304AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f4569da16f304ae(regime);
                    bencher.iter(|| rust_1f4569da16f304ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F4569DA16F304AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f4569da16f304ae(regime);
                    bencher.iter(|| reference_1f4569da16f304ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BCE70909F886DBFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bce70909f886dbfb(regime);
                    bencher.iter(|| native_bce70909f886dbfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BCE70909F886DBFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bce70909f886dbfb(regime);
                    bencher.iter(|| rust_bce70909f886dbfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BCE70909F886DBFB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bce70909f886dbfb(regime);
                    bencher.iter(|| reference_bce70909f886dbfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FCFAC6681A6F3818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fcfac6681a6f3818(regime);
                    bencher.iter(|| native_fcfac6681a6f3818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCFAC6681A6F3818.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcfac6681a6f3818(regime);
                    bencher.iter(|| rust_fcfac6681a6f3818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCFAC6681A6F3818.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcfac6681a6f3818(regime);
                    bencher.iter(|| reference_fcfac6681a6f3818(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7FB5C5CF3C9E8B26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7fb5c5cf3c9e8b26(regime);
                    bencher.iter(|| native_7fb5c5cf3c9e8b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7FB5C5CF3C9E8B26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7fb5c5cf3c9e8b26(regime);
                    bencher.iter(|| rust_7fb5c5cf3c9e8b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7FB5C5CF3C9E8B26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7fb5c5cf3c9e8b26(regime);
                    bencher.iter(|| reference_7fb5c5cf3c9e8b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2C30E10E99827AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2c30e10e99827ad(regime);
                    bencher.iter(|| native_d2c30e10e99827ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2C30E10E99827AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2c30e10e99827ad(regime);
                    bencher.iter(|| rust_d2c30e10e99827ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2C30E10E99827AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2c30e10e99827ad(regime);
                    bencher.iter(|| reference_d2c30e10e99827ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CC6FCB4047B20AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cc6fcb4047b20aff(regime);
                    bencher.iter(|| native_cc6fcb4047b20aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC6FCB4047B20AFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc6fcb4047b20aff(regime);
                    bencher.iter(|| rust_cc6fcb4047b20aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC6FCB4047B20AFF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc6fcb4047b20aff(regime);
                    bencher.iter(|| reference_cc6fcb4047b20aff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D3131973E0A8A77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d3131973e0a8a77(regime);
                    bencher.iter(|| native_7d3131973e0a8a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D3131973E0A8A77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d3131973e0a8a77(regime);
                    bencher.iter(|| rust_7d3131973e0a8a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D3131973E0A8A77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d3131973e0a8a77(regime);
                    bencher.iter(|| reference_7d3131973e0a8a77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_07D3C39823D22EED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_07d3c39823d22eed(regime);
                    bencher.iter(|| native_07d3c39823d22eed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07D3C39823D22EED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07d3c39823d22eed(regime);
                    bencher.iter(|| rust_07d3c39823d22eed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07D3C39823D22EED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07d3c39823d22eed(regime);
                    bencher.iter(|| reference_07d3c39823d22eed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_711BAA8434C4214E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_711baa8434c4214e(regime);
                    bencher.iter(|| native_711baa8434c4214e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_711BAA8434C4214E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_711baa8434c4214e(regime);
                    bencher.iter(|| rust_711baa8434c4214e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_711BAA8434C4214E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_711baa8434c4214e(regime);
                    bencher.iter(|| reference_711baa8434c4214e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F87C670D0D91F449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f87c670d0d91f449(regime);
                    bencher.iter(|| native_f87c670d0d91f449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F87C670D0D91F449.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f87c670d0d91f449(regime);
                    bencher.iter(|| rust_f87c670d0d91f449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F87C670D0D91F449.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f87c670d0d91f449(regime);
                    bencher.iter(|| reference_f87c670d0d91f449(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2D28BCC1F66EFA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2d28bcc1f66efa7(regime);
                    bencher.iter(|| native_e2d28bcc1f66efa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2D28BCC1F66EFA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2d28bcc1f66efa7(regime);
                    bencher.iter(|| rust_e2d28bcc1f66efa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2D28BCC1F66EFA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2d28bcc1f66efa7(regime);
                    bencher.iter(|| reference_e2d28bcc1f66efa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2EAC96BEEEDC6860.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2eac96beeedc6860(regime);
                    bencher.iter(|| native_2eac96beeedc6860(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EAC96BEEEDC6860.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2eac96beeedc6860(regime);
                    bencher.iter(|| rust_2eac96beeedc6860(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EAC96BEEEDC6860.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2eac96beeedc6860(regime);
                    bencher.iter(|| reference_2eac96beeedc6860(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7556FF36AC382C0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7556ff36ac382c0b(regime);
                    bencher.iter(|| rust_7556ff36ac382c0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7556FF36AC382C0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7556ff36ac382c0b(regime);
                    bencher.iter(|| reference_7556ff36ac382c0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E13ADE62F6729FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e13ade62f6729ff2(regime);
                    bencher.iter(|| native_e13ade62f6729ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E13ADE62F6729FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e13ade62f6729ff2(regime);
                    bencher.iter(|| rust_e13ade62f6729ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E13ADE62F6729FF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e13ade62f6729ff2(regime);
                    bencher.iter(|| reference_e13ade62f6729ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D9581EE6D38AD22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d9581ee6d38ad22(regime);
                    bencher.iter(|| native_9d9581ee6d38ad22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9D9581EE6D38AD22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9d9581ee6d38ad22(regime);
                    bencher.iter(|| rust_9d9581ee6d38ad22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9D9581EE6D38AD22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9d9581ee6d38ad22(regime);
                    bencher.iter(|| reference_9d9581ee6d38ad22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D5BDBCFBB40CF3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d5bdbcfbb40cf3b(regime);
                    bencher.iter(|| native_7d5bdbcfbb40cf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7D5BDBCFBB40CF3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7d5bdbcfbb40cf3b(regime);
                    bencher.iter(|| rust_7d5bdbcfbb40cf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7D5BDBCFBB40CF3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7d5bdbcfbb40cf3b(regime);
                    bencher.iter(|| reference_7d5bdbcfbb40cf3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02540AAA4C7A6566.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02540aaa4c7a6566(regime);
                    bencher.iter(|| rust_02540aaa4c7a6566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02540AAA4C7A6566.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02540aaa4c7a6566(regime);
                    bencher.iter(|| reference_02540aaa4c7a6566(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B676CC04DE7F15CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b676cc04de7f15cd(regime);
                    bencher.iter(|| native_b676cc04de7f15cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B676CC04DE7F15CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b676cc04de7f15cd(regime);
                    bencher.iter(|| rust_b676cc04de7f15cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B676CC04DE7F15CD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b676cc04de7f15cd(regime);
                    bencher.iter(|| reference_b676cc04de7f15cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2010269695BED5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2010269695bed5a(regime);
                    bencher.iter(|| native_b2010269695bed5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2010269695BED5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2010269695bed5a(regime);
                    bencher.iter(|| rust_b2010269695bed5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2010269695BED5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2010269695bed5a(regime);
                    bencher.iter(|| reference_b2010269695bed5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26BB429570CE323D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26bb429570ce323d(regime);
                    bencher.iter(|| native_26bb429570ce323d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26BB429570CE323D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26bb429570ce323d(regime);
                    bencher.iter(|| rust_26bb429570ce323d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26BB429570CE323D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26bb429570ce323d(regime);
                    bencher.iter(|| reference_26bb429570ce323d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB71849D35545026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db71849d35545026(regime);
                    bencher.iter(|| native_db71849d35545026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB71849D35545026.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db71849d35545026(regime);
                    bencher.iter(|| rust_db71849d35545026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB71849D35545026.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db71849d35545026(regime);
                    bencher.iter(|| reference_db71849d35545026(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1EC81E63E7E1D8A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1ec81e63e7e1d8a2(regime);
                    bencher.iter(|| native_1ec81e63e7e1d8a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1EC81E63E7E1D8A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1ec81e63e7e1d8a2(regime);
                    bencher.iter(|| rust_1ec81e63e7e1d8a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1EC81E63E7E1D8A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1ec81e63e7e1d8a2(regime);
                    bencher.iter(|| reference_1ec81e63e7e1d8a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE0C6C5E621868E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe0c6c5e621868e0(regime);
                    bencher.iter(|| rust_fe0c6c5e621868e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE0C6C5E621868E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe0c6c5e621868e0(regime);
                    bencher.iter(|| reference_fe0c6c5e621868e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D7E64296FD8D423.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d7e64296fd8d423(regime);
                    bencher.iter(|| native_2d7e64296fd8d423(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D7E64296FD8D423.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d7e64296fd8d423(regime);
                    bencher.iter(|| rust_2d7e64296fd8d423(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D7E64296FD8D423.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d7e64296fd8d423(regime);
                    bencher.iter(|| reference_2d7e64296fd8d423(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7220E8E99E8CB3B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7220e8e99e8cb3b(regime);
                    bencher.iter(|| rust_b7220e8e99e8cb3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7220E8E99E8CB3B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7220e8e99e8cb3b(regime);
                    bencher.iter(|| reference_b7220e8e99e8cb3b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA2F272C8B1C6F9A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da2f272c8b1c6f9a(regime);
                    bencher.iter(|| rust_da2f272c8b1c6f9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA2F272C8B1C6F9A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da2f272c8b1c6f9a(regime);
                    bencher.iter(|| reference_da2f272c8b1c6f9a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B22BE196868E2F4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b22be196868e2f4a(regime);
                    bencher.iter(|| native_b22be196868e2f4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B22BE196868E2F4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b22be196868e2f4a(regime);
                    bencher.iter(|| rust_b22be196868e2f4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B22BE196868E2F4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b22be196868e2f4a(regime);
                    bencher.iter(|| reference_b22be196868e2f4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1785C9EEF754E16D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1785c9eef754e16d(regime);
                    bencher.iter(|| native_1785c9eef754e16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1785C9EEF754E16D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1785c9eef754e16d(regime);
                    bencher.iter(|| rust_1785c9eef754e16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1785C9EEF754E16D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1785c9eef754e16d(regime);
                    bencher.iter(|| reference_1785c9eef754e16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE74A776C1D34E13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de74a776c1d34e13(regime);
                    bencher.iter(|| native_de74a776c1d34e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DE74A776C1D34E13.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_de74a776c1d34e13(regime);
                    bencher.iter(|| rust_de74a776c1d34e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DE74A776C1D34E13.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_de74a776c1d34e13(regime);
                    bencher.iter(|| reference_de74a776c1d34e13(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7057F1DD41AB37E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7057f1dd41ab37e2(regime);
                    bencher.iter(|| native_7057f1dd41ab37e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7057F1DD41AB37E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7057f1dd41ab37e2(regime);
                    bencher.iter(|| rust_7057f1dd41ab37e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7057F1DD41AB37E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7057f1dd41ab37e2(regime);
                    bencher.iter(|| reference_7057f1dd41ab37e2(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_840088E39960B4D1 , RUST_840088E39960B4D1 , REFERENCE_840088E39960B4D1 , NATIVE_486480164C53530E , RUST_486480164C53530E , REFERENCE_486480164C53530E , NATIVE_1F4569DA16F304AE , RUST_1F4569DA16F304AE , REFERENCE_1F4569DA16F304AE , NATIVE_BCE70909F886DBFB , RUST_BCE70909F886DBFB , REFERENCE_BCE70909F886DBFB , NATIVE_FCFAC6681A6F3818 , RUST_FCFAC6681A6F3818 , REFERENCE_FCFAC6681A6F3818 , NATIVE_7FB5C5CF3C9E8B26 , RUST_7FB5C5CF3C9E8B26 , REFERENCE_7FB5C5CF3C9E8B26 , NATIVE_D2C30E10E99827AD , RUST_D2C30E10E99827AD , REFERENCE_D2C30E10E99827AD , NATIVE_CC6FCB4047B20AFF , RUST_CC6FCB4047B20AFF , REFERENCE_CC6FCB4047B20AFF , NATIVE_7D3131973E0A8A77 , RUST_7D3131973E0A8A77 , REFERENCE_7D3131973E0A8A77 , NATIVE_07D3C39823D22EED , RUST_07D3C39823D22EED , REFERENCE_07D3C39823D22EED , NATIVE_711BAA8434C4214E , RUST_711BAA8434C4214E , REFERENCE_711BAA8434C4214E , NATIVE_F87C670D0D91F449 , RUST_F87C670D0D91F449 , REFERENCE_F87C670D0D91F449 , NATIVE_E2D28BCC1F66EFA7 , RUST_E2D28BCC1F66EFA7 , REFERENCE_E2D28BCC1F66EFA7 , NATIVE_2EAC96BEEEDC6860 , RUST_2EAC96BEEEDC6860 , REFERENCE_2EAC96BEEEDC6860 , RUST_7556FF36AC382C0B , REFERENCE_7556FF36AC382C0B , NATIVE_E13ADE62F6729FF2 , RUST_E13ADE62F6729FF2 , REFERENCE_E13ADE62F6729FF2 , NATIVE_9D9581EE6D38AD22 , RUST_9D9581EE6D38AD22 , REFERENCE_9D9581EE6D38AD22 , NATIVE_7D5BDBCFBB40CF3B , RUST_7D5BDBCFBB40CF3B , REFERENCE_7D5BDBCFBB40CF3B , RUST_02540AAA4C7A6566 , REFERENCE_02540AAA4C7A6566 , NATIVE_B676CC04DE7F15CD , RUST_B676CC04DE7F15CD , REFERENCE_B676CC04DE7F15CD , NATIVE_B2010269695BED5A , RUST_B2010269695BED5A , REFERENCE_B2010269695BED5A , NATIVE_26BB429570CE323D , RUST_26BB429570CE323D , REFERENCE_26BB429570CE323D , NATIVE_DB71849D35545026 , RUST_DB71849D35545026 , REFERENCE_DB71849D35545026 , NATIVE_1EC81E63E7E1D8A2 , RUST_1EC81E63E7E1D8A2 , REFERENCE_1EC81E63E7E1D8A2 , RUST_FE0C6C5E621868E0 , REFERENCE_FE0C6C5E621868E0 , NATIVE_2D7E64296FD8D423 , RUST_2D7E64296FD8D423 , REFERENCE_2D7E64296FD8D423 , RUST_B7220E8E99E8CB3B , REFERENCE_B7220E8E99E8CB3B , RUST_DA2F272C8B1C6F9A , REFERENCE_DA2F272C8B1C6F9A , NATIVE_B22BE196868E2F4A , RUST_B22BE196868E2F4A , REFERENCE_B22BE196868E2F4A , NATIVE_1785C9EEF754E16D , RUST_1785C9EEF754E16D , REFERENCE_1785C9EEF754E16D , NATIVE_DE74A776C1D34E13 , RUST_DE74A776C1D34E13 , REFERENCE_DE74A776C1D34E13 , NATIVE_7057F1DD41AB37E2 , RUST_7057F1DD41AB37E2 , REFERENCE_7057F1DD41AB37E2] , } , } ,);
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
