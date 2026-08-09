//! Count workloads for related pcre expressions.

#![recursion_limit = "512"]

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_backreference_001";
regexity::regex!(
    Native0,
    "^(((.*?/)?authors/)?id/)?([A-Z])/(\\4[A-Z])/(\\5[-A-Z0-9]*)/",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^(((?=.*(::))(?!.*\\3.+\\3))\\3?|([\\dA-F]{1,4}(\\3|:\\b|$)|\\2))(?4){5}((?4){2}|(((2[0-4]|1\\d|[1-9])?\\d|25[0-5])\\.?\\b){4})$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "^(.*)-(.*-\\d+\\w*) \\2$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "^(.\\xff.\\xff).\\xff.\\xff\\1(?!\\1)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "^(?:\\s*\\$this->(\\w+)\\s*=\\s*\\$(\\1)\\s*;)*\\s*$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^(['\"])(.*)\\1", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "^([^\\s]+)\\s+[^@]+@@(I|R|S):(\\1)\\s+[^\\s]+$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "^(`{3,4}).*?\\n.*?\\1$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "^<!DOCTYPE svg PUBLIC (['\"])(.+?)\\1 (['\"])(.+?)\\3\\s*>$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "^[\\-+](['\\\"]?)(.*)\\1$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "^\\$PHPMAILER_LANG\\['([a-z\\d_]+)'\\]\\s*=\\s*([\"'])(.+)*?\\2;",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "^\\s*SHOW\\s+(?:TABLE\\s+STATUS|(?:FULL\\s+)?TABLES).+WHERE\\s+Name\\s*=\\s*(\"|')((?:[0-9a-zA-Z$_.-]|[\\xC2-\\xDF][\\x80-\\xBF])+)\\1",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "^\\s*SHOW\\s+(?:TABLE\\s+STATUS|(?:FULL\\s+)?TABLES)\\s+(?:WHERE\\s+Name\\s+)?LIKE\\s*(\"|')((?:[\\\\0-9a-zA-Z$_.-]|[\\xC2-\\xDF][\\x80-\\xBF])+)%?\\1",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "^INSERT INTO (`|'|\"|)([^\\s\\1]+)\\1",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "^type:\\s*('|\")?(\\w+)\\1?\\s*(?:\\#.*)?$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "^url\\(\\s*(['\\\"]?)(.*)(\\g1)\\s*\\)$",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "item(\\d+)\\.(X-ABRELATEDNAMES)([^:]*?):(.*?)item\\1.X-ABLabel:(?:_\\$!<)?([\\w() -]*)(?:>!\\$_)?.",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "href=(\"|')(https?://[^\"']+)\\1", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "href=([\"'])[^\"']*\\?attachment_id=(\\d+)[^\"']*\\1",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "src=(['\"])(.+?)\\1", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
static ENTRIES: [support::Entry; 20usize] = [
    support::Entry {
        local: 0usize,
        index: 8752usize,
        id: "5816bbf8ecafcfb8",
        pattern: "^(((.*?/)?authors/)?id/)?([A-Z])/(\\4[A-Z])/(\\5[-A-Z0-9]*)/",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/DistnameInfo.pm",
        dialect: "pcre",
        native: Some(native_count_0),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(((.*?/)?authors/)?id/)?([A-Z])/(\\4[A-Z])/(\\5[-A-Z0-9]*)/\n                                      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 8754usize,
        id: "d080f33e05f2b528",
        pattern: "^(((?=.*(::))(?!.*\\3.+\\3))\\3?|([\\dA-F]{1,4}(\\3|:\\b|$)|\\2))(?4){5}((?4){2}|(((2[0-4]|1\\d|[1-9])?\\d|25[0-5])\\.?\\b){4})$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-http.php",
        dialect: "pcre",
        native: Some(native_count_1),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(((?=.*(::))(?!.*\\3.+\\3))\\3?|([\\dA-F]{1,4}(\\3|:\\b|$)|\\2))(?4){5}((?4){2}|(((2[0-4]|1\\d|[1-9])?\\d|25[0-5])\\.?\\b){4})$\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 8845usize,
        id: "e583481c482e5815",
        pattern: "^(.*)-(.*-\\d+\\w*) \\2$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/nim.rb",
        dialect: "pcre",
        native: Some(native_count_2),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(.*)-(.*-\\d+\\w*) \\2$\n                      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 8958usize,
        id: "d713b1e733b2c4db",
        pattern: "^(.\\xff.\\xff).\\xff.\\xff\\1(?!\\1)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Suricon2018/Detect_Malicious_Communications_Even_Under_TLS.rules",
        dialect: "pcre",
        native: Some(native_count_3),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(.\\xff.\\xff).\\xff.\\xff\\1(?!\\1)\n                           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 9222usize,
        id: "06578739e1bc670a",
        pattern: "^(?:\\s*\\$this->(\\w+)\\s*=\\s*\\$(\\1)\\s*;)*\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/turbo-ext/bin/generate-parser-actions.php",
        dialect: "pcre",
        native: Some(native_count_4),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(?:\\s*\\$this->(\\w+)\\s*=\\s*\\$(\\1)\\s*;)*\\s*$\n                                  ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 9618usize,
        id: "89358bf62563b05b",
        pattern: "^(['\"])(.*)\\1",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/Action/Notify.pm",
        dialect: "pcre",
        native: Some(native_count_5),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(['\"])(.*)\\1\n               ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 9814usize,
        id: "80d2215812cf627c",
        pattern: "^([^\\s]+)\\s+[^@]+@@(I|R|S):(\\1)\\s+[^\\s]+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/nim.rb",
        dialect: "pcre",
        native: Some(native_count_6),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^([^\\s]+)\\s+[^@]+@@(I|R|S):(\\1)\\s+[^\\s]+$\n                                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 10095usize,
        id: "ae7d81a1b50f3002",
        pattern: "^(`{3,4}).*?\\n.*?\\1$",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
        dialect: "pcre",
        native: Some(native_count_7),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(`{3,4}).*?\\n.*?\\1$\n                     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 10556usize,
        id: "5f0b7c1d2add3750",
        pattern: "^<!DOCTYPE svg PUBLIC (['\"])(.+?)\\1 (['\"])(.+?)\\3\\s*>$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Media/File/SvgContentValidator.php",
        dialect: "pcre",
        native: Some(native_count_8),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^<!DOCTYPE svg PUBLIC (['\"])(.+?)\\1 (['\"])(.+?)\\3\\s*>$\n                                     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 11230usize,
        id: "c6778788c3fc5bce",
        pattern: "^[\\-+](['\\\"]?)(.*)\\1$",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Phpt/TestCase.php",
        dialect: "pcre",
        native: Some(native_count_9),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^[\\-+](['\\\"]?)(.*)\\1$\n                      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 11701usize,
        id: "bc8e32c891d801c2",
        pattern: "^\\$PHPMAILER_LANG\\['([a-z\\d_]+)'\\]\\s*=\\s*([\"'])(.+)*?\\2;",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
        dialect: "pcre",
        native: Some(native_count_10),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\$PHPMAILER_LANG\\['([a-z\\d_]+)'\\]\\s*=\\s*([\"'])(.+)*?\\2;\n                                                         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 12166usize,
        id: "e2855ad300cc8ec6",
        pattern: "^\\s*SHOW\\s+(?:TABLE\\s+STATUS|(?:FULL\\s+)?TABLES).+WHERE\\s+Name\\s*=\\s*(\"|')((?:[0-9a-zA-Z$_.-]|[\\xC2-\\xDF][\\x80-\\xBF])+)\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
        dialect: "pcre",
        native: Some(native_count_11),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\s*SHOW\\s+(?:TABLE\\s+STATUS|(?:FULL\\s+)?TABLES).+WHERE\\s+Name\\s*=\\s*(\"|')((?:[0-9a-zA-Z$_.-]|[\\xC2-\\xDF][\\x80-\\xBF])+)\\1\n                                                                                                                           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 12167usize,
        id: "c5802b3d5226d82b",
        pattern: "^\\s*SHOW\\s+(?:TABLE\\s+STATUS|(?:FULL\\s+)?TABLES)\\s+(?:WHERE\\s+Name\\s+)?LIKE\\s*(\"|')((?:[\\\\0-9a-zA-Z$_.-]|[\\xC2-\\xDF][\\x80-\\xBF])+)%?\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
        dialect: "pcre",
        native: Some(native_count_12),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^\\s*SHOW\\s+(?:TABLE\\s+STATUS|(?:FULL\\s+)?TABLES)\\s+(?:WHERE\\s+Name\\s+)?LIKE\\s*(\"|')((?:[\\\\0-9a-zA-Z$_.-]|[\\xC2-\\xDF][\\x80-\\xBF])+)%?\\1\n                                                                                                                                        ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 10779usize,
        id: "27f3143f9134ede3",
        pattern: "^INSERT INTO (`|'|\"|)([^\\s\\1]+)\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Server/Status/Monitor.php",
        dialect: "pcre",
        native: Some(native_count_13),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^INSERT INTO (`|'|\"|)([^\\s\\1]+)\\1\n                              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 12884usize,
        id: "96c5b599a4c71adb",
        pattern: "^type:\\s*('|\")?(\\w+)\\1?\\s*(?:\\#.*)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Extension/ExtensionDiscovery.php",
        dialect: "pcre",
        native: Some(native_count_14),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^type:\\s*('|\")?(\\w+)\\1?\\s*(?:\\#.*)?$\n                        ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 12893usize,
        id: "e19ebdddc558b994",
        pattern: "^url\\(\\s*(['\\\"]?)(.*)(\\g1)\\s*\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
        dialect: "pcre",
        native: Some(native_count_15),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^url\\(\\s*(['\\\"]?)(.*)(\\g1)\\s*\\)$\n                          ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 13490usize,
        id: "a751a21647173646",
        pattern: "item(\\d+)\\.(X-ABRELATEDNAMES)([^:]*?):(.*?)item\\1.X-ABLabel:(?:_\\$!<)?([\\w() -]*)(?:>!\\$_)?.",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
        dialect: "pcre",
        native: Some(native_count_16),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    item(\\d+)\\.(X-ABRELATEDNAMES)([^:]*?):(.*?)item\\1.X-ABLabel:(?:_\\$!<)?([\\w() -]*)(?:>!\\$_)?.\n                                                   ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 13362usize,
        id: "93359b74b063dfe9",
        pattern: "href=(\"|')(https?://[^\"']+)\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Advisory/Advisor.php",
        dialect: "pcre",
        native: Some(native_count_17),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    href=(\"|')(https?://[^\"']+)\\1\n                               ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 13363usize,
        id: "910c07cc5c04936d",
        pattern: "href=([\"'])[^\"']*\\?attachment_id=(\\d+)[^\"']*\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/post.php",
        dialect: "pcre",
        native: Some(native_count_18),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    href=([\"'])[^\"']*\\?attachment_id=(\\d+)[^\"']*\\1\n                                                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 13763usize,
        id: "292fc4fb0a6b7b46",
        pattern: "src=(['\"])(.+?)\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
        dialect: "pcre",
        native: Some(native_count_19),
        rust: None,
        native_compilation: support::Compilation {
            status: "accepted",
            error: None,
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    src=(['\"])(.+?)\\1\n                   ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_5816bbf8ecafcfb8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5816BBF8ECAFCFB8,
        GROUP_NAME,
        "count_pcre_authors_id_a_z_5816bbf8ecafcfb8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::space_run(args = (8usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::alternating(args = (10usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5816bbf8ecafcfb8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5816bbf8ecafcfb8)]
    fn native_5816bbf8ecafcfb8(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5816bbf8ecafcfb8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d080f33e05f2b528(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D080F33E05F2B528,
        GROUP_NAME,
        "count_pcre_3_3_3_da_d080f33e05f2b528"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::space_run(args = (8usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::alternating(args = (10usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d080f33e05f2b528)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d080f33e05f2b528)]
    fn native_d080f33e05f2b528(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d080f33e05f2b528"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e583481c482e5815(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E583481C482E5815,
        GROUP_NAME,
        "count_pcre_d_w_2_e583481c482e5815"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e583481c482e5815)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e583481c482e5815)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e583481c482e5815)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e583481c482e5815)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e583481c482e5815)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e583481c482e5815)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e583481c482e5815)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e583481c482e5815)]
    #[bench::space_run(args = (8usize), setup = setup_native_e583481c482e5815)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e583481c482e5815)]
    #[bench::alternating(args = (10usize), setup = setup_native_e583481c482e5815)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e583481c482e5815)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e583481c482e5815)]
    fn native_e583481c482e5815(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e583481c482e5815"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d713b1e733b2c4db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D713B1E733B2C4DB,
        GROUP_NAME,
        "count_pcre_xff_xff_xff_xff_d713b1e733b2c4db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::space_run(args = (8usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::alternating(args = (10usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d713b1e733b2c4db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d713b1e733b2c4db)]
    fn native_d713b1e733b2c4db(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d713b1e733b2c4db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06578739e1bc670a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_06578739E1BC670A,
        GROUP_NAME,
        "count_pcre_s_this_w_s_06578739e1bc670a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_06578739e1bc670a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06578739e1bc670a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06578739e1bc670a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06578739e1bc670a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06578739e1bc670a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06578739e1bc670a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06578739e1bc670a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06578739e1bc670a)]
    #[bench::space_run(args = (8usize), setup = setup_native_06578739e1bc670a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06578739e1bc670a)]
    #[bench::alternating(args = (10usize), setup = setup_native_06578739e1bc670a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06578739e1bc670a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06578739e1bc670a)]
    fn native_06578739e1bc670a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06578739e1bc670a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_89358bf62563b05b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_89358BF62563B05B, GROUP_NAME, "count_pcre_1_89358bf62563b05b")]
    #[bench::empty(args = (0usize), setup = setup_native_89358bf62563b05b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_89358bf62563b05b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_89358bf62563b05b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_89358bf62563b05b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_89358bf62563b05b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_89358bf62563b05b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_89358bf62563b05b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_89358bf62563b05b)]
    #[bench::space_run(args = (8usize), setup = setup_native_89358bf62563b05b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_89358bf62563b05b)]
    #[bench::alternating(args = (10usize), setup = setup_native_89358bf62563b05b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_89358bf62563b05b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_89358bf62563b05b)]
    fn native_89358bf62563b05b(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_89358bf62563b05b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_80d2215812cf627c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_80D2215812CF627C,
        GROUP_NAME,
        "count_pcre_s_s_i_r_80d2215812cf627c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_80d2215812cf627c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_80d2215812cf627c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_80d2215812cf627c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_80d2215812cf627c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_80d2215812cf627c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_80d2215812cf627c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_80d2215812cf627c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_80d2215812cf627c)]
    #[bench::space_run(args = (8usize), setup = setup_native_80d2215812cf627c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_80d2215812cf627c)]
    #[bench::alternating(args = (10usize), setup = setup_native_80d2215812cf627c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_80d2215812cf627c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_80d2215812cf627c)]
    fn native_80d2215812cf627c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_80d2215812cf627c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae7d81a1b50f3002(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE7D81A1B50F3002,
        GROUP_NAME,
        "count_pcre_3_4_n_1_ae7d81a1b50f3002"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae7d81a1b50f3002)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae7d81a1b50f3002)]
    fn native_ae7d81a1b50f3002(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae7d81a1b50f3002"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5f0b7c1d2add3750(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5F0B7C1D2ADD3750,
        GROUP_NAME,
        "count_pcre_doctype_svg_public_1_5f0b7c1d2add3750"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::space_run(args = (8usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::alternating(args = (10usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5f0b7c1d2add3750)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5f0b7c1d2add3750)]
    fn native_5f0b7c1d2add3750(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5f0b7c1d2add3750"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c6778788c3fc5bce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C6778788C3FC5BCE, GROUP_NAME, "count_pcre_1_c6778788c3fc5bce")]
    #[bench::empty(args = (0usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::space_run(args = (8usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::alternating(args = (10usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c6778788c3fc5bce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c6778788c3fc5bce)]
    fn native_c6778788c3fc5bce(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c6778788c3fc5bce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc8e32c891d801c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC8E32C891D801C2,
        GROUP_NAME,
        "count_pcre_phpmailer_lang_a_z_bc8e32c891d801c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc8e32c891d801c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc8e32c891d801c2)]
    fn native_bc8e32c891d801c2(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc8e32c891d801c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2855ad300cc8ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E2855AD300CC8EC6,
        GROUP_NAME,
        "count_pcre_s_show_s_table_e2855ad300cc8ec6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2855ad300cc8ec6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2855ad300cc8ec6)]
    fn native_e2855ad300cc8ec6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2855ad300cc8ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5802b3d5226d82b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5802B3D5226D82B,
        GROUP_NAME,
        "count_pcre_s_show_s_table_c5802b3d5226d82b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5802b3d5226d82b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5802b3d5226d82b)]
    fn native_c5802b3d5226d82b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5802b3d5226d82b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27f3143f9134ede3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_27F3143F9134EDE3,
        GROUP_NAME,
        "count_pcre_insert_into_s_1_27f3143f9134ede3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::space_run(args = (8usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::alternating(args = (10usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27f3143f9134ede3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27f3143f9134ede3)]
    fn native_27f3143f9134ede3(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27f3143f9134ede3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_96c5b599a4c71adb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_96C5B599A4C71ADB,
        GROUP_NAME,
        "count_pcre_type_s_w_1_96c5b599a4c71adb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::space_run(args = (8usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::alternating(args = (10usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_96c5b599a4c71adb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_96c5b599a4c71adb)]
    fn native_96c5b599a4c71adb(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_96c5b599a4c71adb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e19ebdddc558b994(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E19EBDDDC558B994,
        GROUP_NAME,
        "count_pcre_url_s_g1_s_e19ebdddc558b994"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::space_run(args = (8usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::alternating(args = (10usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e19ebdddc558b994)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e19ebdddc558b994)]
    fn native_e19ebdddc558b994(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e19ebdddc558b994"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a751a21647173646(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A751A21647173646,
        GROUP_NAME,
        "count_pcre_item_d_x_abrelatednames_a751a21647173646"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a751a21647173646)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a751a21647173646)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a751a21647173646)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a751a21647173646)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a751a21647173646)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a751a21647173646)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a751a21647173646)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a751a21647173646)]
    #[bench::space_run(args = (8usize), setup = setup_native_a751a21647173646)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a751a21647173646)]
    #[bench::alternating(args = (10usize), setup = setup_native_a751a21647173646)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a751a21647173646)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a751a21647173646)]
    fn native_a751a21647173646(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a751a21647173646"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93359b74b063dfe9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93359B74B063DFE9,
        GROUP_NAME,
        "count_pcre_href_https_1_93359b74b063dfe9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::space_run(args = (8usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::alternating(args = (10usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93359b74b063dfe9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93359b74b063dfe9)]
    fn native_93359b74b063dfe9(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93359b74b063dfe9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_910c07cc5c04936d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_910C07CC5C04936D,
        GROUP_NAME,
        "count_pcre_href_attachment_id_d_910c07cc5c04936d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::space_run(args = (8usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::alternating(args = (10usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_910c07cc5c04936d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_910c07cc5c04936d)]
    fn native_910c07cc5c04936d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_910c07cc5c04936d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_292fc4fb0a6b7b46(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_292FC4FB0A6B7B46,
        GROUP_NAME,
        "count_pcre_src_1_292fc4fb0a6b7b46"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::zero_run(args = (7usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::space_run(args = (8usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::newline_run(args = (9usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::alternating(args = (10usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_292fc4fb0a6b7b46)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_292fc4fb0a6b7b46)]
    fn native_292fc4fb0a6b7b46(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_292fc4fb0a6b7b46"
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
                criterion::BenchmarkId::new(NATIVE_5816BBF8ECAFCFB8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5816bbf8ecafcfb8(regime);
                    bencher.iter(|| native_5816bbf8ecafcfb8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D080F33E05F2B528.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d080f33e05f2b528(regime);
                    bencher.iter(|| native_d080f33e05f2b528(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E583481C482E5815.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e583481c482e5815(regime);
                    bencher.iter(|| native_e583481c482e5815(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D713B1E733B2C4DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d713b1e733b2c4db(regime);
                    bencher.iter(|| native_d713b1e733b2c4db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06578739E1BC670A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06578739e1bc670a(regime);
                    bencher.iter(|| native_06578739e1bc670a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_89358BF62563B05B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_89358bf62563b05b(regime);
                    bencher.iter(|| native_89358bf62563b05b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_80D2215812CF627C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_80d2215812cf627c(regime);
                    bencher.iter(|| native_80d2215812cf627c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE7D81A1B50F3002.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae7d81a1b50f3002(regime);
                    bencher.iter(|| native_ae7d81a1b50f3002(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5F0B7C1D2ADD3750.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5f0b7c1d2add3750(regime);
                    bencher.iter(|| native_5f0b7c1d2add3750(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C6778788C3FC5BCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c6778788c3fc5bce(regime);
                    bencher.iter(|| native_c6778788c3fc5bce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC8E32C891D801C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc8e32c891d801c2(regime);
                    bencher.iter(|| native_bc8e32c891d801c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2855AD300CC8EC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2855ad300cc8ec6(regime);
                    bencher.iter(|| native_e2855ad300cc8ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5802B3D5226D82B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5802b3d5226d82b(regime);
                    bencher.iter(|| native_c5802b3d5226d82b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27F3143F9134EDE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27f3143f9134ede3(regime);
                    bencher.iter(|| native_27f3143f9134ede3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_96C5B599A4C71ADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_96c5b599a4c71adb(regime);
                    bencher.iter(|| native_96c5b599a4c71adb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E19EBDDDC558B994.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e19ebdddc558b994(regime);
                    bencher.iter(|| native_e19ebdddc558b994(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A751A21647173646.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a751a21647173646(regime);
                    bencher.iter(|| native_a751a21647173646(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93359B74B063DFE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93359b74b063dfe9(regime);
                    bencher.iter(|| native_93359b74b063dfe9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_910C07CC5C04936D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_910c07cc5c04936d(regime);
                    bencher.iter(|| native_910c07cc5c04936d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_292FC4FB0A6B7B46.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_292fc4fb0a6b7b46(regime);
                    bencher.iter(|| native_292fc4fb0a6b7b46(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5816BBF8ECAFCFB8 , NATIVE_D080F33E05F2B528 , NATIVE_E583481C482E5815 , NATIVE_D713B1E733B2C4DB , NATIVE_06578739E1BC670A , NATIVE_89358BF62563B05B , NATIVE_80D2215812CF627C , NATIVE_AE7D81A1B50F3002 , NATIVE_5F0B7C1D2ADD3750 , NATIVE_C6778788C3FC5BCE , NATIVE_BC8E32C891D801C2 , NATIVE_E2855AD300CC8EC6 , NATIVE_C5802B3D5226D82B , NATIVE_27F3143F9134EDE3 , NATIVE_96C5B599A4C71ADB , NATIVE_E19EBDDDC558B994 , NATIVE_A751A21647173646 , NATIVE_93359B74B063DFE9 , NATIVE_910C07CC5C04936D , NATIVE_292FC4FB0A6B7B46] , } , } ,);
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
