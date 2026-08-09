//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_016";
regexity::regex!(Native0, "^HTTP/(\\d+)\\.(\\d+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^HTTP/(\\d+)\\.(\\d+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^https://codeberg\\.org/([\\w-]+)/([\\w-]+)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^https://codeberg\\.org/([\\w-]+)/([\\w-]+)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^data:image\\/([^,]+),(.+)$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^data:image\\/([^,]+),(.+)$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "\\Ahttps://huggingface\\.co/datasets/([\\w.-]+)/([\\w.-]+)(?:/embed/viewer)?\\z",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "\\Ahttps://huggingface\\.co/datasets/([\\w.-]+)/([\\w.-]+)(?:/embed/viewer)?\\z",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "\\Ahttps://huggingface\\.co/spaces/([\\w.-]+)/([\\w.-]+)/?\\z",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "\\Ahttps://huggingface\\.co/spaces/([\\w.-]+)/([\\w.-]+)/?\\z",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^https://github\\.com/([^/]+)/([^/]+)/tree/([^/]+)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^https://github\\.com/([^/]+)/([^/]+)/tree/([^/]+)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^options_([^_]+)_([^_]+)_(.+)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^options_([^_]+)_([^_]+)_(.+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^pkg://([^/]+)/([^@]+)@(\\S+) +(...)$",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^pkg://([^/]+)/([^@]+)@(\\S+) +(...)$",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^pkg://([^/]+)/([^@]+)@(\\S+) +(\\S+) +(.....)$",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^pkg://([^/]+)/([^@]+)@(\\S+) +(\\S+) +(.....)$",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^ (\\d+) \\. (\\d+) \\. (\\d+) \\. (\\d+) \\z",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^ (\\d+) \\. (\\d+) \\. (\\d+) \\. (\\d+) \\z",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^ (\\d+) \\. (\\d+) \\. (\\d+) \\.? \\z",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^ (\\d+) \\. (\\d+) \\. (\\d+) \\.? \\z",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^decimal\\((\\d+),(\\d+)\\)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^decimal\\((\\d+),(\\d+)\\)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^float\\((\\d+),(\\d+)\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^float\\((\\d+),(\\d+)\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^        '([^'/]+)' => \\['(.+)'\\],$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^        '([^'/]+)' => \\['(.+)'\\],$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^stackPos - \\((\\d+) - (\\d+)\\)$",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^stackPos - \\((\\d+) - (\\d+)\\)$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^ (\\d+) \\. (\\d+) \\.? \\z", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^ (\\d+) \\. (\\d+) \\.? \\z", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^rcmail_action_([^_]+)_(.*)$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^rcmail_action_([^_]+)_(.*)$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^I wait (\\d+) second(s?)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^I wait (\\d+) second(s?)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\^([^\\^\\s]+)\\^", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\^([^\\^\\s]+)\\^", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^package (\\S+);", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^package (\\S+);", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^find_([\\w]+)_by_", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^find_([\\w]+)_by_", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^Basic realm=\"([^\\\"]+)\"", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^Basic realm=\"([^\\\"]+)\"", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^@charset \"([^\"]+)\";", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^@charset \"([^\"]+)\";", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^\\[([^\\]]+)\\]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^\\[([^\\]]+)\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\Ahttps://static\\.crates\\.io/crates/([^/]+)/",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\Ahttps://static\\.crates\\.io/crates/([^/]+)/",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^drop(.+)table$", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^drop(.+)table$", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^create(.+)table$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^create(.+)table$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^'(\\d+)'::\"bit\"$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^'(\\d+)'::\"bit\"$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^preg\\:\\/(.+)\\/$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^preg\\:\\/(.+)\\/$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^get(.+)Attribute$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^get(.+)Attribute$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^preg:\\/(.+)\\/$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^preg:\\/(.+)\\/$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^msgstr\\[(\\d+)\\]\\s+(\".*\")", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^msgstr\\[(\\d+)\\]\\s+(\".*\")", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10730usize,
        id: "7bc6f3955e8c5024",
        pattern: "^HTTP/(\\d+)\\.(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/File/Fetch.pm",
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
        index: 12602usize,
        id: "aadc04c9613504b5",
        pattern: "^https://codeberg\\.org/([\\w-]+)/([\\w-]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_auditor.rb",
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
        index: 12460usize,
        id: "b5c2450f902c7f0d",
        pattern: "^data:image\\/([^,]+),(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 7232usize,
        id: "10a5aaa86c0e715f",
        pattern: "\\Ahttps://huggingface\\.co/datasets/([\\w.-]+)/([\\w.-]+)(?:/embed/viewer)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/huggingface_tag.rb",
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
        index: 7233usize,
        id: "723057997d2f14d1",
        pattern: "\\Ahttps://huggingface\\.co/spaces/([\\w.-]+)/([\\w.-]+)/?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/huggingface_tag.rb",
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
        index: 12605usize,
        id: "e128a223ce9accd7",
        pattern: "^https://github\\.com/([^/]+)/([^/]+)/tree/([^/]+)",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/utils/request.rs#L58",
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
        index: 12758usize,
        id: "7b9fca2a31087c64",
        pattern: "^options_([^_]+)_([^_]+)_(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/getid3.php",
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
        index: 12786usize,
        id: "545750fcd910b2a6",
        pattern: "^pkg://([^/]+)/([^@]+)@(\\S+) +(...)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/pkg.rb",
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
        index: 12787usize,
        id: "da1db8ad3d2135cc",
        pattern: "^pkg://([^/]+)/([^@]+)@(\\S+) +(\\S+) +(.....)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/pkg.rb",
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
        index: 8581usize,
        id: "a82e624ba928a37d",
        pattern: "^ (\\d+) \\. (\\d+) \\. (\\d+) \\. (\\d+) \\z",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
        index: 8582usize,
        id: "579f23c1fd0503d0",
        pattern: "^ (\\d+) \\. (\\d+) \\. (\\d+) \\.? \\z",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
        index: 12463usize,
        id: "36b8d465dc6d04f7",
        pattern: "^decimal\\((\\d+),(\\d+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/Zend/Db/Adapter/Pdo/Mysql.php",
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
        index: 12520usize,
        id: "d9097390cdc6c454",
        pattern: "^float\\((\\d+),(\\d+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/Zend/Db/Adapter/Pdo/Mysql.php",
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
        index: 8575usize,
        id: "e6d33b67da3108d2",
        pattern: "^        '([^'/]+)' => \\['(.+)'\\],$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Mime/Resources/bin/update_mime_types.php",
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
        index: 12857usize,
        id: "f53d5c76486305b4",
        pattern: "^stackPos - \\((\\d+) - (\\d+)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/turbo-ext/bin/generate-parser-actions.php",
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
        index: 8583usize,
        id: "d000ffff677ac314",
        pattern: "^ (\\d+) \\. (\\d+) \\.? \\z",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/NetSet.pm",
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
        index: 12813usize,
        id: "9ba6765656089c4c",
        pattern: "^rcmail_action_([^_]+)_(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/iniset.php",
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
        index: 10777usize,
        id: "02092f675450d402",
        pattern: "^I wait (\\d+) second(s?)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 11947usize,
        id: "01bbbd78832b449c",
        pattern: "^\\^([^\\^\\s]+)\\^",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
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
        index: 12776usize,
        id: "141a14eb2758fb4b",
        pattern: "^package (\\S+);",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/contrib/extension-convert.pl",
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
        index: 12517usize,
        id: "3abbf011ae00f243",
        pattern: "^find_([\\w]+)_by_",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/ORM/Table.php",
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
        index: 10678usize,
        id: "96d6a6f8aaf51b87",
        pattern: "^Basic realm=\"([^\\\"]+)\"",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Root/HTTPget.pm",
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
        index: 10658usize,
        id: "d780d6256c98c572",
        pattern: "^@charset \"([^\"]+)\";",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Asset/CssOptimizer.php",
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
        index: 11899usize,
        id: "e24a6b6743369822",
        pattern: "^\\[([^\\]]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
        index: 7241usize,
        id: "fa1f3b0986ee23f3",
        pattern: "\\Ahttps://static\\.crates\\.io/crates/([^/]+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 12482usize,
        id: "2deb4eedd5d332b2",
        pattern: "^drop(.+)table$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 12430usize,
        id: "4a4493ebcd1aef0f",
        pattern: "^create(.+)table$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 8722usize,
        id: "6b22d815b7cd6694",
        pattern: "^'(\\d+)'::\"bit\"$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/pgsql/Schema.php",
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
        index: 12795usize,
        id: "b6089b285607adb5",
        pattern: "^preg\\:\\/(.+)\\/$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/TestSuite/TestCase.php",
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
        index: 12528usize,
        id: "d6b17c2098a2b4dd",
        pattern: "^get(.+)Attribute$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Eloquent/ModelInspector.php",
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
        index: 12794usize,
        id: "f3bd8cc34332e337",
        pattern: "^preg:\\/(.+)\\/$",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/TestSuite/TestCase.php",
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
        index: 12720usize,
        id: "e31107ce23f8f410",
        pattern: "^msgstr\\[(\\d+)\\]\\s+(\".*\")",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pomo/po.php",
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
    fn setup_native_7bc6f3955e8c5024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BC6F3955E8C5024,
        GROUP_NAME,
        "count_pcre_http_d_d_7bc6f3955e8c5024"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bc6f3955e8c5024)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bc6f3955e8c5024)]
    fn native_7bc6f3955e8c5024(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bc6f3955e8c5024"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bc6f3955e8c5024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7BC6F3955E8C5024,
        GROUP_NAME,
        "count_rust_http_d_d_7bc6f3955e8c5024"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bc6f3955e8c5024)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bc6f3955e8c5024)]
    fn rust_7bc6f3955e8c5024(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bc6f3955e8c5024"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bc6f3955e8c5024(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BC6F3955E8C5024,
        GROUP_NAME,
        "count_rust_http_d_d_7bc6f3955e8c5024"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bc6f3955e8c5024)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bc6f3955e8c5024)]
    fn reference_7bc6f3955e8c5024(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bc6f3955e8c5024"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aadc04c9613504b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AADC04C9613504B5,
        GROUP_NAME,
        "count_pcre_https_codeberg_org_w_aadc04c9613504b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aadc04c9613504b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aadc04c9613504b5)]
    fn native_aadc04c9613504b5(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aadc04c9613504b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aadc04c9613504b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AADC04C9613504B5,
        GROUP_NAME,
        "count_rust_https_codeberg_org_w_aadc04c9613504b5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aadc04c9613504b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aadc04c9613504b5)]
    fn rust_aadc04c9613504b5(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aadc04c9613504b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aadc04c9613504b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AADC04C9613504B5,
        GROUP_NAME,
        "count_rust_https_codeberg_org_w_aadc04c9613504b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aadc04c9613504b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aadc04c9613504b5)]
    fn reference_aadc04c9613504b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aadc04c9613504b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5c2450f902c7f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5C2450F902C7F0D,
        GROUP_NAME,
        "count_pcre_data_image_b5c2450f902c7f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5c2450f902c7f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5c2450f902c7f0d)]
    fn native_b5c2450f902c7f0d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5c2450f902c7f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b5c2450f902c7f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B5C2450F902C7F0D,
        GROUP_NAME,
        "count_rust_data_image_b5c2450f902c7f0d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b5c2450f902c7f0d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b5c2450f902c7f0d)]
    fn rust_b5c2450f902c7f0d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b5c2450f902c7f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b5c2450f902c7f0d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B5C2450F902C7F0D,
        GROUP_NAME,
        "count_rust_data_image_b5c2450f902c7f0d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b5c2450f902c7f0d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b5c2450f902c7f0d)]
    fn reference_b5c2450f902c7f0d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b5c2450f902c7f0d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10a5aaa86c0e715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10A5AAA86C0E715F,
        GROUP_NAME,
        "count_pcre_ahttps_huggingface_co_datase_10a5aaa86c0e715f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::space_run(args = (8usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::alternating(args = (10usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10a5aaa86c0e715f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10a5aaa86c0e715f)]
    fn native_10a5aaa86c0e715f(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10a5aaa86c0e715f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10a5aaa86c0e715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10A5AAA86C0E715F,
        GROUP_NAME,
        "count_rust_ahttps_huggingface_co_datase_10a5aaa86c0e715f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10a5aaa86c0e715f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10a5aaa86c0e715f)]
    fn rust_10a5aaa86c0e715f(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10a5aaa86c0e715f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10a5aaa86c0e715f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10A5AAA86C0E715F,
        GROUP_NAME,
        "count_rust_ahttps_huggingface_co_datase_10a5aaa86c0e715f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10a5aaa86c0e715f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10a5aaa86c0e715f)]
    fn reference_10a5aaa86c0e715f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10a5aaa86c0e715f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_723057997d2f14d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_723057997D2F14D1,
        GROUP_NAME,
        "count_pcre_ahttps_huggingface_co_spaces_723057997d2f14d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_723057997d2f14d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_723057997d2f14d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_723057997d2f14d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_723057997d2f14d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_723057997d2f14d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_723057997d2f14d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_723057997d2f14d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_723057997d2f14d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_723057997d2f14d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_723057997d2f14d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_723057997d2f14d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_723057997d2f14d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_723057997d2f14d1)]
    fn native_723057997d2f14d1(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_723057997d2f14d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_723057997d2f14d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_723057997D2F14D1,
        GROUP_NAME,
        "count_rust_ahttps_huggingface_co_spaces_723057997d2f14d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_723057997d2f14d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_723057997d2f14d1)]
    fn rust_723057997d2f14d1(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_723057997d2f14d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_723057997d2f14d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_723057997D2F14D1,
        GROUP_NAME,
        "count_rust_ahttps_huggingface_co_spaces_723057997d2f14d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_723057997d2f14d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_723057997d2f14d1)]
    fn reference_723057997d2f14d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_723057997d2f14d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e128a223ce9accd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E128A223CE9ACCD7,
        GROUP_NAME,
        "count_pcre_https_github_com_tree_e128a223ce9accd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::space_run(args = (8usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::alternating(args = (10usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e128a223ce9accd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e128a223ce9accd7)]
    fn native_e128a223ce9accd7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e128a223ce9accd7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e128a223ce9accd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E128A223CE9ACCD7,
        GROUP_NAME,
        "count_rust_https_github_com_tree_e128a223ce9accd7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e128a223ce9accd7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e128a223ce9accd7)]
    fn rust_e128a223ce9accd7(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e128a223ce9accd7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e128a223ce9accd7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E128A223CE9ACCD7,
        GROUP_NAME,
        "count_rust_https_github_com_tree_e128a223ce9accd7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e128a223ce9accd7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e128a223ce9accd7)]
    fn reference_e128a223ce9accd7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e128a223ce9accd7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b9fca2a31087c64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B9FCA2A31087C64,
        GROUP_NAME,
        "count_pcre_options_7b9fca2a31087c64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b9fca2a31087c64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b9fca2a31087c64)]
    fn native_7b9fca2a31087c64(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b9fca2a31087c64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b9fca2a31087c64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B9FCA2A31087C64,
        GROUP_NAME,
        "count_rust_options_7b9fca2a31087c64"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b9fca2a31087c64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b9fca2a31087c64)]
    fn rust_7b9fca2a31087c64(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b9fca2a31087c64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b9fca2a31087c64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B9FCA2A31087C64,
        GROUP_NAME,
        "count_rust_options_7b9fca2a31087c64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b9fca2a31087c64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b9fca2a31087c64)]
    fn reference_7b9fca2a31087c64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b9fca2a31087c64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_545750fcd910b2a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_545750FCD910B2A6,
        GROUP_NAME,
        "count_pcre_pkg_s_545750fcd910b2a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_545750fcd910b2a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_545750fcd910b2a6)]
    fn native_545750fcd910b2a6(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_545750fcd910b2a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_545750fcd910b2a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_545750FCD910B2A6, GROUP_NAME, "count_rust_pkg_s_545750fcd910b2a6")]
    #[bench::empty(args = (0usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_545750fcd910b2a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_545750fcd910b2a6)]
    fn rust_545750fcd910b2a6(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_545750fcd910b2a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_545750fcd910b2a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_545750FCD910B2A6,
        GROUP_NAME,
        "count_rust_pkg_s_545750fcd910b2a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_545750fcd910b2a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_545750fcd910b2a6)]
    fn reference_545750fcd910b2a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_545750fcd910b2a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_da1db8ad3d2135cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DA1DB8AD3D2135CC,
        GROUP_NAME,
        "count_pcre_pkg_s_s_da1db8ad3d2135cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_da1db8ad3d2135cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_da1db8ad3d2135cc)]
    fn native_da1db8ad3d2135cc(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_da1db8ad3d2135cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da1db8ad3d2135cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA1DB8AD3D2135CC,
        GROUP_NAME,
        "count_rust_pkg_s_s_da1db8ad3d2135cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da1db8ad3d2135cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da1db8ad3d2135cc)]
    fn rust_da1db8ad3d2135cc(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da1db8ad3d2135cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da1db8ad3d2135cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA1DB8AD3D2135CC,
        GROUP_NAME,
        "count_rust_pkg_s_s_da1db8ad3d2135cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da1db8ad3d2135cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da1db8ad3d2135cc)]
    fn reference_da1db8ad3d2135cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da1db8ad3d2135cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a82e624ba928a37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A82E624BA928A37D,
        GROUP_NAME,
        "count_pcre_d_d_d_d_a82e624ba928a37d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::space_run(args = (8usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::alternating(args = (10usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a82e624ba928a37d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a82e624ba928a37d)]
    fn native_a82e624ba928a37d(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a82e624ba928a37d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a82e624ba928a37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A82E624BA928A37D,
        GROUP_NAME,
        "count_rust_d_d_d_d_a82e624ba928a37d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a82e624ba928a37d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a82e624ba928a37d)]
    fn rust_a82e624ba928a37d(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a82e624ba928a37d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a82e624ba928a37d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A82E624BA928A37D,
        GROUP_NAME,
        "count_rust_d_d_d_d_a82e624ba928a37d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a82e624ba928a37d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a82e624ba928a37d)]
    fn reference_a82e624ba928a37d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a82e624ba928a37d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_579f23c1fd0503d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_579F23C1FD0503D0,
        GROUP_NAME,
        "count_pcre_d_d_d_z_579f23c1fd0503d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_579f23c1fd0503d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_579f23c1fd0503d0)]
    fn native_579f23c1fd0503d0(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_579f23c1fd0503d0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_579f23c1fd0503d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_579F23C1FD0503D0,
        GROUP_NAME,
        "count_rust_d_d_d_z_579f23c1fd0503d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_579f23c1fd0503d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_579f23c1fd0503d0)]
    fn rust_579f23c1fd0503d0(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_579f23c1fd0503d0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_579f23c1fd0503d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_579F23C1FD0503D0,
        GROUP_NAME,
        "count_rust_d_d_d_z_579f23c1fd0503d0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_579f23c1fd0503d0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_579f23c1fd0503d0)]
    fn reference_579f23c1fd0503d0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_579f23c1fd0503d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_36b8d465dc6d04f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_36B8D465DC6D04F7,
        GROUP_NAME,
        "count_pcre_decimal_d_d_36b8d465dc6d04f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_36b8d465dc6d04f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_36b8d465dc6d04f7)]
    fn native_36b8d465dc6d04f7(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_36b8d465dc6d04f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_36b8d465dc6d04f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_36B8D465DC6D04F7,
        GROUP_NAME,
        "count_rust_decimal_d_d_36b8d465dc6d04f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_36b8d465dc6d04f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_36b8d465dc6d04f7)]
    fn rust_36b8d465dc6d04f7(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_36b8d465dc6d04f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_36b8d465dc6d04f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_36B8D465DC6D04F7,
        GROUP_NAME,
        "count_rust_decimal_d_d_36b8d465dc6d04f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_36b8d465dc6d04f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_36b8d465dc6d04f7)]
    fn reference_36b8d465dc6d04f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_36b8d465dc6d04f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9097390cdc6c454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9097390CDC6C454,
        GROUP_NAME,
        "count_pcre_float_d_d_d9097390cdc6c454"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9097390cdc6c454)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9097390cdc6c454)]
    fn native_d9097390cdc6c454(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9097390cdc6c454"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9097390cdc6c454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9097390CDC6C454,
        GROUP_NAME,
        "count_rust_float_d_d_d9097390cdc6c454"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9097390cdc6c454)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9097390cdc6c454)]
    fn rust_d9097390cdc6c454(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9097390cdc6c454"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9097390cdc6c454(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9097390CDC6C454,
        GROUP_NAME,
        "count_rust_float_d_d_d9097390cdc6c454"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9097390cdc6c454)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9097390cdc6c454)]
    fn reference_d9097390cdc6c454(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9097390cdc6c454"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6d33b67da3108d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6D33B67DA3108D2,
        GROUP_NAME,
        "count_pcre_pattern_e6d33b67da3108d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6d33b67da3108d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6d33b67da3108d2)]
    fn native_e6d33b67da3108d2(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6d33b67da3108d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6d33b67da3108d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6D33B67DA3108D2,
        GROUP_NAME,
        "count_rust_pattern_e6d33b67da3108d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6d33b67da3108d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6d33b67da3108d2)]
    fn rust_e6d33b67da3108d2(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6d33b67da3108d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6d33b67da3108d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6D33B67DA3108D2,
        GROUP_NAME,
        "count_rust_pattern_e6d33b67da3108d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6d33b67da3108d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6d33b67da3108d2)]
    fn reference_e6d33b67da3108d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6d33b67da3108d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f53d5c76486305b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F53D5C76486305B4,
        GROUP_NAME,
        "count_pcre_stackpos_d_d_f53d5c76486305b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f53d5c76486305b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f53d5c76486305b4)]
    fn native_f53d5c76486305b4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f53d5c76486305b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f53d5c76486305b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F53D5C76486305B4,
        GROUP_NAME,
        "count_rust_stackpos_d_d_f53d5c76486305b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f53d5c76486305b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f53d5c76486305b4)]
    fn rust_f53d5c76486305b4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f53d5c76486305b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f53d5c76486305b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F53D5C76486305B4,
        GROUP_NAME,
        "count_rust_stackpos_d_d_f53d5c76486305b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f53d5c76486305b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f53d5c76486305b4)]
    fn reference_f53d5c76486305b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f53d5c76486305b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d000ffff677ac314(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D000FFFF677AC314,
        GROUP_NAME,
        "count_pcre_d_d_z_d000ffff677ac314"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d000ffff677ac314)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d000ffff677ac314)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d000ffff677ac314)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d000ffff677ac314)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d000ffff677ac314)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d000ffff677ac314)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d000ffff677ac314)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d000ffff677ac314)]
    #[bench::space_run(args = (8usize), setup = setup_native_d000ffff677ac314)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d000ffff677ac314)]
    #[bench::alternating(args = (10usize), setup = setup_native_d000ffff677ac314)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d000ffff677ac314)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d000ffff677ac314)]
    fn native_d000ffff677ac314(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d000ffff677ac314"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d000ffff677ac314(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D000FFFF677AC314, GROUP_NAME, "count_rust_d_d_z_d000ffff677ac314")]
    #[bench::empty(args = (0usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d000ffff677ac314)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d000ffff677ac314)]
    fn rust_d000ffff677ac314(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d000ffff677ac314"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d000ffff677ac314(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D000FFFF677AC314,
        GROUP_NAME,
        "count_rust_d_d_z_d000ffff677ac314"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d000ffff677ac314)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d000ffff677ac314)]
    fn reference_d000ffff677ac314(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d000ffff677ac314"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9ba6765656089c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9BA6765656089C4C,
        GROUP_NAME,
        "count_pcre_rcmail_action_9ba6765656089c4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9ba6765656089c4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9ba6765656089c4c)]
    fn native_9ba6765656089c4c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9ba6765656089c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ba6765656089c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9BA6765656089C4C,
        GROUP_NAME,
        "count_rust_rcmail_action_9ba6765656089c4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ba6765656089c4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ba6765656089c4c)]
    fn rust_9ba6765656089c4c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ba6765656089c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ba6765656089c4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9BA6765656089C4C,
        GROUP_NAME,
        "count_rust_rcmail_action_9ba6765656089c4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ba6765656089c4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ba6765656089c4c)]
    fn reference_9ba6765656089c4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ba6765656089c4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02092f675450d402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02092F675450D402,
        GROUP_NAME,
        "count_pcre_i_wait_d_second_02092f675450d402"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02092f675450d402)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02092f675450d402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02092f675450d402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02092f675450d402)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02092f675450d402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02092f675450d402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02092f675450d402)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02092f675450d402)]
    #[bench::space_run(args = (8usize), setup = setup_native_02092f675450d402)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02092f675450d402)]
    #[bench::alternating(args = (10usize), setup = setup_native_02092f675450d402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02092f675450d402)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02092f675450d402)]
    fn native_02092f675450d402(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02092f675450d402"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02092f675450d402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02092F675450D402,
        GROUP_NAME,
        "count_rust_i_wait_d_second_02092f675450d402"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02092f675450d402)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02092f675450d402)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02092f675450d402)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02092f675450d402)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02092f675450d402)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02092f675450d402)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02092f675450d402)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02092f675450d402)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02092f675450d402)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02092f675450d402)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02092f675450d402)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02092f675450d402)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02092f675450d402)]
    fn rust_02092f675450d402(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02092f675450d402"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02092f675450d402(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02092F675450D402,
        GROUP_NAME,
        "count_rust_i_wait_d_second_02092f675450d402"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02092f675450d402)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02092f675450d402)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02092f675450d402)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02092f675450d402)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02092f675450d402)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02092f675450d402)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02092f675450d402)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02092f675450d402)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02092f675450d402)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02092f675450d402)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02092f675450d402)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02092f675450d402)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02092f675450d402)]
    fn reference_02092f675450d402(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02092f675450d402"
        );
        std::hint::black_box(result)
    }
    fn setup_native_01bbbd78832b449c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_01BBBD78832B449C, GROUP_NAME, "count_pcre_s_01bbbd78832b449c")]
    #[bench::empty(args = (0usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::space_run(args = (8usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::alternating(args = (10usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_01bbbd78832b449c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_01bbbd78832b449c)]
    fn native_01bbbd78832b449c(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_01bbbd78832b449c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_01bbbd78832b449c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_01BBBD78832B449C, GROUP_NAME, "count_rust_s_01bbbd78832b449c")]
    #[bench::empty(args = (0usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_01bbbd78832b449c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_01bbbd78832b449c)]
    fn rust_01bbbd78832b449c(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_01bbbd78832b449c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_01bbbd78832b449c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_01BBBD78832B449C,
        GROUP_NAME,
        "count_rust_s_01bbbd78832b449c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_01bbbd78832b449c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_01bbbd78832b449c)]
    fn reference_01bbbd78832b449c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_01bbbd78832b449c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_141a14eb2758fb4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_141A14EB2758FB4B,
        GROUP_NAME,
        "count_pcre_package_s_141a14eb2758fb4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::space_run(args = (8usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::alternating(args = (10usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_141a14eb2758fb4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_141a14eb2758fb4b)]
    fn native_141a14eb2758fb4b(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_141a14eb2758fb4b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_141a14eb2758fb4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_141A14EB2758FB4B,
        GROUP_NAME,
        "count_rust_package_s_141a14eb2758fb4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_141a14eb2758fb4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_141a14eb2758fb4b)]
    fn rust_141a14eb2758fb4b(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_141a14eb2758fb4b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_141a14eb2758fb4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_141A14EB2758FB4B,
        GROUP_NAME,
        "count_rust_package_s_141a14eb2758fb4b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_141a14eb2758fb4b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_141a14eb2758fb4b)]
    fn reference_141a14eb2758fb4b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_141a14eb2758fb4b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3abbf011ae00f243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3ABBF011AE00F243,
        GROUP_NAME,
        "count_pcre_find_w_by_3abbf011ae00f243"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::space_run(args = (8usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::alternating(args = (10usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3abbf011ae00f243)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3abbf011ae00f243)]
    fn native_3abbf011ae00f243(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3abbf011ae00f243"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3abbf011ae00f243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3ABBF011AE00F243,
        GROUP_NAME,
        "count_rust_find_w_by_3abbf011ae00f243"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3abbf011ae00f243)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3abbf011ae00f243)]
    fn rust_3abbf011ae00f243(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3abbf011ae00f243"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3abbf011ae00f243(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3ABBF011AE00F243,
        GROUP_NAME,
        "count_rust_find_w_by_3abbf011ae00f243"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3abbf011ae00f243)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3abbf011ae00f243)]
    fn reference_3abbf011ae00f243(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3abbf011ae00f243"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_96d6a6f8aaf51b87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_96D6A6F8AAF51B87,
        GROUP_NAME,
        "count_rust_basic_realm_96d6a6f8aaf51b87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_96d6a6f8aaf51b87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_96d6a6f8aaf51b87)]
    fn rust_96d6a6f8aaf51b87(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_96d6a6f8aaf51b87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_96d6a6f8aaf51b87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_96D6A6F8AAF51B87,
        GROUP_NAME,
        "count_rust_basic_realm_96d6a6f8aaf51b87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_96d6a6f8aaf51b87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_96d6a6f8aaf51b87)]
    fn reference_96d6a6f8aaf51b87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_96d6a6f8aaf51b87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d780d6256c98c572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D780D6256C98C572,
        GROUP_NAME,
        "count_rust_charset_d780d6256c98c572"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d780d6256c98c572)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d780d6256c98c572)]
    fn rust_d780d6256c98c572(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d780d6256c98c572"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d780d6256c98c572(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D780D6256C98C572,
        GROUP_NAME,
        "count_rust_charset_d780d6256c98c572"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d780d6256c98c572)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d780d6256c98c572)]
    fn reference_d780d6256c98c572(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d780d6256c98c572"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e24a6b6743369822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E24A6B6743369822,
        GROUP_NAME,
        "count_rust_pattern_e24a6b6743369822"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e24a6b6743369822)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e24a6b6743369822)]
    fn rust_e24a6b6743369822(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e24a6b6743369822"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e24a6b6743369822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E24A6B6743369822,
        GROUP_NAME,
        "count_rust_pattern_e24a6b6743369822"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e24a6b6743369822)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e24a6b6743369822)]
    fn reference_e24a6b6743369822(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e24a6b6743369822"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa1f3b0986ee23f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA1F3B0986EE23F3,
        GROUP_NAME,
        "count_rust_ahttps_static_crates_io_fa1f3b0986ee23f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa1f3b0986ee23f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa1f3b0986ee23f3)]
    fn rust_fa1f3b0986ee23f3(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa1f3b0986ee23f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa1f3b0986ee23f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA1F3B0986EE23F3,
        GROUP_NAME,
        "count_rust_ahttps_static_crates_io_fa1f3b0986ee23f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa1f3b0986ee23f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa1f3b0986ee23f3)]
    fn reference_fa1f3b0986ee23f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa1f3b0986ee23f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2deb4eedd5d332b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2DEB4EEDD5D332B2,
        GROUP_NAME,
        "count_pcre_drop_table_2deb4eedd5d332b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2deb4eedd5d332b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2deb4eedd5d332b2)]
    fn native_2deb4eedd5d332b2(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2deb4eedd5d332b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2deb4eedd5d332b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2DEB4EEDD5D332B2,
        GROUP_NAME,
        "count_rust_drop_table_2deb4eedd5d332b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2deb4eedd5d332b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2deb4eedd5d332b2)]
    fn rust_2deb4eedd5d332b2(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2deb4eedd5d332b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2deb4eedd5d332b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DEB4EEDD5D332B2,
        GROUP_NAME,
        "count_rust_drop_table_2deb4eedd5d332b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2deb4eedd5d332b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2deb4eedd5d332b2)]
    fn reference_2deb4eedd5d332b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2deb4eedd5d332b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4a4493ebcd1aef0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4A4493EBCD1AEF0F,
        GROUP_NAME,
        "count_pcre_create_table_4a4493ebcd1aef0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::space_run(args = (8usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::alternating(args = (10usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4a4493ebcd1aef0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4a4493ebcd1aef0f)]
    fn native_4a4493ebcd1aef0f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4a4493ebcd1aef0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4a4493ebcd1aef0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4A4493EBCD1AEF0F,
        GROUP_NAME,
        "count_rust_create_table_4a4493ebcd1aef0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4a4493ebcd1aef0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4a4493ebcd1aef0f)]
    fn rust_4a4493ebcd1aef0f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4a4493ebcd1aef0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4a4493ebcd1aef0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4A4493EBCD1AEF0F,
        GROUP_NAME,
        "count_rust_create_table_4a4493ebcd1aef0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4a4493ebcd1aef0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4a4493ebcd1aef0f)]
    fn reference_4a4493ebcd1aef0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4a4493ebcd1aef0f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6b22d815b7cd6694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6B22D815B7CD6694,
        GROUP_NAME,
        "count_pcre_d_bit_6b22d815b7cd6694"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::space_run(args = (8usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::alternating(args = (10usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6b22d815b7cd6694)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6b22d815b7cd6694)]
    fn native_6b22d815b7cd6694(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6b22d815b7cd6694"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b22d815b7cd6694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6B22D815B7CD6694, GROUP_NAME, "count_rust_d_bit_6b22d815b7cd6694")]
    #[bench::empty(args = (0usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b22d815b7cd6694)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b22d815b7cd6694)]
    fn rust_6b22d815b7cd6694(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b22d815b7cd6694"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b22d815b7cd6694(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B22D815B7CD6694,
        GROUP_NAME,
        "count_rust_d_bit_6b22d815b7cd6694"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b22d815b7cd6694)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b22d815b7cd6694)]
    fn reference_6b22d815b7cd6694(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b22d815b7cd6694"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6089b285607adb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6089B285607ADB5,
        GROUP_NAME,
        "count_pcre_preg_b6089b285607adb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6089b285607adb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6089b285607adb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6089b285607adb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6089b285607adb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6089b285607adb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6089b285607adb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6089b285607adb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6089b285607adb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6089b285607adb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6089b285607adb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6089b285607adb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6089b285607adb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6089b285607adb5)]
    fn native_b6089b285607adb5(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6089b285607adb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6089b285607adb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B6089B285607ADB5, GROUP_NAME, "count_rust_preg_b6089b285607adb5")]
    #[bench::empty(args = (0usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6089b285607adb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6089b285607adb5)]
    fn rust_b6089b285607adb5(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6089b285607adb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6089b285607adb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6089B285607ADB5,
        GROUP_NAME,
        "count_rust_preg_b6089b285607adb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6089b285607adb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6089b285607adb5)]
    fn reference_b6089b285607adb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6089b285607adb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6b17c2098a2b4dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6B17C2098A2B4DD,
        GROUP_NAME,
        "count_pcre_get_attribute_d6b17c2098a2b4dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6b17c2098a2b4dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6b17c2098a2b4dd)]
    fn native_d6b17c2098a2b4dd(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6b17c2098a2b4dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6b17c2098a2b4dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6B17C2098A2B4DD,
        GROUP_NAME,
        "count_rust_get_attribute_d6b17c2098a2b4dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6b17c2098a2b4dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6b17c2098a2b4dd)]
    fn rust_d6b17c2098a2b4dd(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6b17c2098a2b4dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6b17c2098a2b4dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6B17C2098A2B4DD,
        GROUP_NAME,
        "count_rust_get_attribute_d6b17c2098a2b4dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6b17c2098a2b4dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6b17c2098a2b4dd)]
    fn reference_d6b17c2098a2b4dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6b17c2098a2b4dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3bd8cc34332e337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3BD8CC34332E337,
        GROUP_NAME,
        "count_pcre_preg_f3bd8cc34332e337"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3bd8cc34332e337)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3bd8cc34332e337)]
    fn native_f3bd8cc34332e337(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3bd8cc34332e337"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3bd8cc34332e337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F3BD8CC34332E337, GROUP_NAME, "count_rust_preg_f3bd8cc34332e337")]
    #[bench::empty(args = (0usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3bd8cc34332e337)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3bd8cc34332e337)]
    fn rust_f3bd8cc34332e337(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3bd8cc34332e337"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3bd8cc34332e337(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3BD8CC34332E337,
        GROUP_NAME,
        "count_rust_preg_f3bd8cc34332e337"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3bd8cc34332e337)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3bd8cc34332e337)]
    fn reference_f3bd8cc34332e337(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3bd8cc34332e337"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e31107ce23f8f410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E31107CE23F8F410,
        GROUP_NAME,
        "count_pcre_msgstr_d_s_e31107ce23f8f410"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::space_run(args = (8usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::alternating(args = (10usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e31107ce23f8f410)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e31107ce23f8f410)]
    fn native_e31107ce23f8f410(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e31107ce23f8f410"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e31107ce23f8f410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E31107CE23F8F410,
        GROUP_NAME,
        "count_rust_msgstr_d_s_e31107ce23f8f410"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e31107ce23f8f410)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e31107ce23f8f410)]
    fn rust_e31107ce23f8f410(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e31107ce23f8f410"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e31107ce23f8f410(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E31107CE23F8F410,
        GROUP_NAME,
        "count_rust_msgstr_d_s_e31107ce23f8f410"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e31107ce23f8f410)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e31107ce23f8f410)]
    fn reference_e31107ce23f8f410(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e31107ce23f8f410"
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
                criterion::BenchmarkId::new(NATIVE_7BC6F3955E8C5024.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bc6f3955e8c5024(regime);
                    bencher.iter(|| native_7bc6f3955e8c5024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BC6F3955E8C5024.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bc6f3955e8c5024(regime);
                    bencher.iter(|| rust_7bc6f3955e8c5024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BC6F3955E8C5024.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bc6f3955e8c5024(regime);
                    bencher.iter(|| reference_7bc6f3955e8c5024(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AADC04C9613504B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aadc04c9613504b5(regime);
                    bencher.iter(|| native_aadc04c9613504b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AADC04C9613504B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aadc04c9613504b5(regime);
                    bencher.iter(|| rust_aadc04c9613504b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AADC04C9613504B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aadc04c9613504b5(regime);
                    bencher.iter(|| reference_aadc04c9613504b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5C2450F902C7F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5c2450f902c7f0d(regime);
                    bencher.iter(|| native_b5c2450f902c7f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B5C2450F902C7F0D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b5c2450f902c7f0d(regime);
                    bencher.iter(|| rust_b5c2450f902c7f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B5C2450F902C7F0D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b5c2450f902c7f0d(regime);
                    bencher.iter(|| reference_b5c2450f902c7f0d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10A5AAA86C0E715F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10a5aaa86c0e715f(regime);
                    bencher.iter(|| native_10a5aaa86c0e715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10A5AAA86C0E715F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10a5aaa86c0e715f(regime);
                    bencher.iter(|| rust_10a5aaa86c0e715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10A5AAA86C0E715F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10a5aaa86c0e715f(regime);
                    bencher.iter(|| reference_10a5aaa86c0e715f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_723057997D2F14D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_723057997d2f14d1(regime);
                    bencher.iter(|| native_723057997d2f14d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_723057997D2F14D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_723057997d2f14d1(regime);
                    bencher.iter(|| rust_723057997d2f14d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_723057997D2F14D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_723057997d2f14d1(regime);
                    bencher.iter(|| reference_723057997d2f14d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E128A223CE9ACCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e128a223ce9accd7(regime);
                    bencher.iter(|| native_e128a223ce9accd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E128A223CE9ACCD7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e128a223ce9accd7(regime);
                    bencher.iter(|| rust_e128a223ce9accd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E128A223CE9ACCD7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e128a223ce9accd7(regime);
                    bencher.iter(|| reference_e128a223ce9accd7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B9FCA2A31087C64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b9fca2a31087c64(regime);
                    bencher.iter(|| native_7b9fca2a31087c64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B9FCA2A31087C64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b9fca2a31087c64(regime);
                    bencher.iter(|| rust_7b9fca2a31087c64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B9FCA2A31087C64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b9fca2a31087c64(regime);
                    bencher.iter(|| reference_7b9fca2a31087c64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_545750FCD910B2A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_545750fcd910b2a6(regime);
                    bencher.iter(|| native_545750fcd910b2a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_545750FCD910B2A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_545750fcd910b2a6(regime);
                    bencher.iter(|| rust_545750fcd910b2a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_545750FCD910B2A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_545750fcd910b2a6(regime);
                    bencher.iter(|| reference_545750fcd910b2a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DA1DB8AD3D2135CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_da1db8ad3d2135cc(regime);
                    bencher.iter(|| native_da1db8ad3d2135cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA1DB8AD3D2135CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da1db8ad3d2135cc(regime);
                    bencher.iter(|| rust_da1db8ad3d2135cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA1DB8AD3D2135CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da1db8ad3d2135cc(regime);
                    bencher.iter(|| reference_da1db8ad3d2135cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A82E624BA928A37D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a82e624ba928a37d(regime);
                    bencher.iter(|| native_a82e624ba928a37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A82E624BA928A37D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a82e624ba928a37d(regime);
                    bencher.iter(|| rust_a82e624ba928a37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A82E624BA928A37D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a82e624ba928a37d(regime);
                    bencher.iter(|| reference_a82e624ba928a37d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_579F23C1FD0503D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_579f23c1fd0503d0(regime);
                    bencher.iter(|| native_579f23c1fd0503d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_579F23C1FD0503D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_579f23c1fd0503d0(regime);
                    bencher.iter(|| rust_579f23c1fd0503d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_579F23C1FD0503D0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_579f23c1fd0503d0(regime);
                    bencher.iter(|| reference_579f23c1fd0503d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_36B8D465DC6D04F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_36b8d465dc6d04f7(regime);
                    bencher.iter(|| native_36b8d465dc6d04f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_36B8D465DC6D04F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_36b8d465dc6d04f7(regime);
                    bencher.iter(|| rust_36b8d465dc6d04f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_36B8D465DC6D04F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_36b8d465dc6d04f7(regime);
                    bencher.iter(|| reference_36b8d465dc6d04f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9097390CDC6C454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9097390cdc6c454(regime);
                    bencher.iter(|| native_d9097390cdc6c454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9097390CDC6C454.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9097390cdc6c454(regime);
                    bencher.iter(|| rust_d9097390cdc6c454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9097390CDC6C454.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9097390cdc6c454(regime);
                    bencher.iter(|| reference_d9097390cdc6c454(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6D33B67DA3108D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6d33b67da3108d2(regime);
                    bencher.iter(|| native_e6d33b67da3108d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6D33B67DA3108D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6d33b67da3108d2(regime);
                    bencher.iter(|| rust_e6d33b67da3108d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6D33B67DA3108D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6d33b67da3108d2(regime);
                    bencher.iter(|| reference_e6d33b67da3108d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F53D5C76486305B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f53d5c76486305b4(regime);
                    bencher.iter(|| native_f53d5c76486305b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F53D5C76486305B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f53d5c76486305b4(regime);
                    bencher.iter(|| rust_f53d5c76486305b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F53D5C76486305B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f53d5c76486305b4(regime);
                    bencher.iter(|| reference_f53d5c76486305b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D000FFFF677AC314.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d000ffff677ac314(regime);
                    bencher.iter(|| native_d000ffff677ac314(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D000FFFF677AC314.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d000ffff677ac314(regime);
                    bencher.iter(|| rust_d000ffff677ac314(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D000FFFF677AC314.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d000ffff677ac314(regime);
                    bencher.iter(|| reference_d000ffff677ac314(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9BA6765656089C4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9ba6765656089c4c(regime);
                    bencher.iter(|| native_9ba6765656089c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9BA6765656089C4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ba6765656089c4c(regime);
                    bencher.iter(|| rust_9ba6765656089c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9BA6765656089C4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ba6765656089c4c(regime);
                    bencher.iter(|| reference_9ba6765656089c4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02092F675450D402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02092f675450d402(regime);
                    bencher.iter(|| native_02092f675450d402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02092F675450D402.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02092f675450d402(regime);
                    bencher.iter(|| rust_02092f675450d402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02092F675450D402.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02092f675450d402(regime);
                    bencher.iter(|| reference_02092f675450d402(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_01BBBD78832B449C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_01bbbd78832b449c(regime);
                    bencher.iter(|| native_01bbbd78832b449c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_01BBBD78832B449C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_01bbbd78832b449c(regime);
                    bencher.iter(|| rust_01bbbd78832b449c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_01BBBD78832B449C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_01bbbd78832b449c(regime);
                    bencher.iter(|| reference_01bbbd78832b449c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_141A14EB2758FB4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_141a14eb2758fb4b(regime);
                    bencher.iter(|| native_141a14eb2758fb4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_141A14EB2758FB4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_141a14eb2758fb4b(regime);
                    bencher.iter(|| rust_141a14eb2758fb4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_141A14EB2758FB4B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_141a14eb2758fb4b(regime);
                    bencher.iter(|| reference_141a14eb2758fb4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ABBF011AE00F243.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3abbf011ae00f243(regime);
                    bencher.iter(|| native_3abbf011ae00f243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3ABBF011AE00F243.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3abbf011ae00f243(regime);
                    bencher.iter(|| rust_3abbf011ae00f243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3ABBF011AE00F243.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3abbf011ae00f243(regime);
                    bencher.iter(|| reference_3abbf011ae00f243(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_96D6A6F8AAF51B87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_96d6a6f8aaf51b87(regime);
                    bencher.iter(|| rust_96d6a6f8aaf51b87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_96D6A6F8AAF51B87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_96d6a6f8aaf51b87(regime);
                    bencher.iter(|| reference_96d6a6f8aaf51b87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D780D6256C98C572.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d780d6256c98c572(regime);
                    bencher.iter(|| rust_d780d6256c98c572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D780D6256C98C572.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d780d6256c98c572(regime);
                    bencher.iter(|| reference_d780d6256c98c572(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E24A6B6743369822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e24a6b6743369822(regime);
                    bencher.iter(|| rust_e24a6b6743369822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E24A6B6743369822.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e24a6b6743369822(regime);
                    bencher.iter(|| reference_e24a6b6743369822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA1F3B0986EE23F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa1f3b0986ee23f3(regime);
                    bencher.iter(|| rust_fa1f3b0986ee23f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA1F3B0986EE23F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa1f3b0986ee23f3(regime);
                    bencher.iter(|| reference_fa1f3b0986ee23f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DEB4EEDD5D332B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2deb4eedd5d332b2(regime);
                    bencher.iter(|| native_2deb4eedd5d332b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DEB4EEDD5D332B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2deb4eedd5d332b2(regime);
                    bencher.iter(|| rust_2deb4eedd5d332b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DEB4EEDD5D332B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2deb4eedd5d332b2(regime);
                    bencher.iter(|| reference_2deb4eedd5d332b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4A4493EBCD1AEF0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4a4493ebcd1aef0f(regime);
                    bencher.iter(|| native_4a4493ebcd1aef0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4A4493EBCD1AEF0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4a4493ebcd1aef0f(regime);
                    bencher.iter(|| rust_4a4493ebcd1aef0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4A4493EBCD1AEF0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4a4493ebcd1aef0f(regime);
                    bencher.iter(|| reference_4a4493ebcd1aef0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6B22D815B7CD6694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6b22d815b7cd6694(regime);
                    bencher.iter(|| native_6b22d815b7cd6694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B22D815B7CD6694.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b22d815b7cd6694(regime);
                    bencher.iter(|| rust_6b22d815b7cd6694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B22D815B7CD6694.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b22d815b7cd6694(regime);
                    bencher.iter(|| reference_6b22d815b7cd6694(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6089B285607ADB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6089b285607adb5(regime);
                    bencher.iter(|| native_b6089b285607adb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6089B285607ADB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6089b285607adb5(regime);
                    bencher.iter(|| rust_b6089b285607adb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6089B285607ADB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6089b285607adb5(regime);
                    bencher.iter(|| reference_b6089b285607adb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6B17C2098A2B4DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6b17c2098a2b4dd(regime);
                    bencher.iter(|| native_d6b17c2098a2b4dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6B17C2098A2B4DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6b17c2098a2b4dd(regime);
                    bencher.iter(|| rust_d6b17c2098a2b4dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6B17C2098A2B4DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6b17c2098a2b4dd(regime);
                    bencher.iter(|| reference_d6b17c2098a2b4dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3BD8CC34332E337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3bd8cc34332e337(regime);
                    bencher.iter(|| native_f3bd8cc34332e337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3BD8CC34332E337.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3bd8cc34332e337(regime);
                    bencher.iter(|| rust_f3bd8cc34332e337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3BD8CC34332E337.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3bd8cc34332e337(regime);
                    bencher.iter(|| reference_f3bd8cc34332e337(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E31107CE23F8F410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e31107ce23f8f410(regime);
                    bencher.iter(|| native_e31107ce23f8f410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E31107CE23F8F410.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e31107ce23f8f410(regime);
                    bencher.iter(|| rust_e31107ce23f8f410(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E31107CE23F8F410.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e31107ce23f8f410(regime);
                    bencher.iter(|| reference_e31107ce23f8f410(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_7BC6F3955E8C5024 , RUST_7BC6F3955E8C5024 , REFERENCE_7BC6F3955E8C5024 , NATIVE_AADC04C9613504B5 , RUST_AADC04C9613504B5 , REFERENCE_AADC04C9613504B5 , NATIVE_B5C2450F902C7F0D , RUST_B5C2450F902C7F0D , REFERENCE_B5C2450F902C7F0D , NATIVE_10A5AAA86C0E715F , RUST_10A5AAA86C0E715F , REFERENCE_10A5AAA86C0E715F , NATIVE_723057997D2F14D1 , RUST_723057997D2F14D1 , REFERENCE_723057997D2F14D1 , NATIVE_E128A223CE9ACCD7 , RUST_E128A223CE9ACCD7 , REFERENCE_E128A223CE9ACCD7 , NATIVE_7B9FCA2A31087C64 , RUST_7B9FCA2A31087C64 , REFERENCE_7B9FCA2A31087C64 , NATIVE_545750FCD910B2A6 , RUST_545750FCD910B2A6 , REFERENCE_545750FCD910B2A6 , NATIVE_DA1DB8AD3D2135CC , RUST_DA1DB8AD3D2135CC , REFERENCE_DA1DB8AD3D2135CC , NATIVE_A82E624BA928A37D , RUST_A82E624BA928A37D , REFERENCE_A82E624BA928A37D , NATIVE_579F23C1FD0503D0 , RUST_579F23C1FD0503D0 , REFERENCE_579F23C1FD0503D0 , NATIVE_36B8D465DC6D04F7 , RUST_36B8D465DC6D04F7 , REFERENCE_36B8D465DC6D04F7 , NATIVE_D9097390CDC6C454 , RUST_D9097390CDC6C454 , REFERENCE_D9097390CDC6C454 , NATIVE_E6D33B67DA3108D2 , RUST_E6D33B67DA3108D2 , REFERENCE_E6D33B67DA3108D2 , NATIVE_F53D5C76486305B4 , RUST_F53D5C76486305B4 , REFERENCE_F53D5C76486305B4 , NATIVE_D000FFFF677AC314 , RUST_D000FFFF677AC314 , REFERENCE_D000FFFF677AC314 , NATIVE_9BA6765656089C4C , RUST_9BA6765656089C4C , REFERENCE_9BA6765656089C4C , NATIVE_02092F675450D402 , RUST_02092F675450D402 , REFERENCE_02092F675450D402 , NATIVE_01BBBD78832B449C , RUST_01BBBD78832B449C , REFERENCE_01BBBD78832B449C , NATIVE_141A14EB2758FB4B , RUST_141A14EB2758FB4B , REFERENCE_141A14EB2758FB4B , NATIVE_3ABBF011AE00F243 , RUST_3ABBF011AE00F243 , REFERENCE_3ABBF011AE00F243 , RUST_96D6A6F8AAF51B87 , REFERENCE_96D6A6F8AAF51B87 , RUST_D780D6256C98C572 , REFERENCE_D780D6256C98C572 , RUST_E24A6B6743369822 , REFERENCE_E24A6B6743369822 , RUST_FA1F3B0986EE23F3 , REFERENCE_FA1F3B0986EE23F3 , NATIVE_2DEB4EEDD5D332B2 , RUST_2DEB4EEDD5D332B2 , REFERENCE_2DEB4EEDD5D332B2 , NATIVE_4A4493EBCD1AEF0F , RUST_4A4493EBCD1AEF0F , REFERENCE_4A4493EBCD1AEF0F , NATIVE_6B22D815B7CD6694 , RUST_6B22D815B7CD6694 , REFERENCE_6B22D815B7CD6694 , NATIVE_B6089B285607ADB5 , RUST_B6089B285607ADB5 , REFERENCE_B6089B285607ADB5 , NATIVE_D6B17C2098A2B4DD , RUST_D6B17C2098A2B4DD , REFERENCE_D6B17C2098A2B4DD , NATIVE_F3BD8CC34332E337 , RUST_F3BD8CC34332E337 , REFERENCE_F3BD8CC34332E337 , NATIVE_E31107CE23F8F410 , RUST_E31107CE23F8F410 , REFERENCE_E31107CE23F8F410] , } , } ,);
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
