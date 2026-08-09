//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_016";
regexity::regex!(Native0, "\\{\\{CODE(\\d+)\\}\\}", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\{\\{CODE(\\d+)\\}\\}", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\{\\{([\\w\\.]+)\\}\\}", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\{\\{([\\w\\.]+)\\}\\}", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "/album=(?<id>\\d+)/", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "/album=(?<id>\\d+)/", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "OS ([\\d_]+) like Mac OS X", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "OS ([\\d_]+) like Mac OS X", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "Can't locate (\\S+)\\.pm", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "Can't locate (\\S+)\\.pm", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\. \\((?<contributors>.+)\\)\\n", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\. \\((?<contributors>.+)\\)\\n", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<mailto:([^>]+)>", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<mailto:([^>]+)>", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "INTERNALDATE \"([^\"]+)\"", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "INTERNALDATE \"([^\"]+)\"", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\"%%ALIAS\"\\{\"([^\"]+)\"\\}", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\"%%ALIAS\"\\{\"([^\"]+)\"\\}", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "-\\*-(?<token>.+)-\\*-", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "-\\*-(?<token>.+)-\\*-", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "PRETTY_NAME=\\\"(.+)\\\"", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "PRETTY_NAME=\\\"(.+)\\\"", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "<([\\w._-]+)>", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "<([\\w._-]+)>", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "<spellresult error=\"([^\"]+)\"", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "<spellresult error=\"([^\"]+)\"", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "with message '(.+)' in", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "with message '(.+)' in", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\[CAPABILITY ([^]]+)\\]", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\[CAPABILITY ([^]]+)\\]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "src=\"\\/([^\"]+)\"", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "src=\"\\/([^\"]+)\"", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\[\\[user:(\\d+)\\]\\]", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\[\\[user:(\\d+)\\]\\]", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "jobs ([a-z\\s]+) config should implement",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "jobs ([a-z\\s]+) config should implement",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "/releases/download/([^/]+)/", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "/releases/download/([^/]+)/", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "src=\"([^\"]+)\"", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "src=\"([^\"]+)\"", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "define\\('_PS_MODE_DEV_', ([^;]+)\\);",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "define\\('_PS_MODE_DEV_', ([^;]+)\\);",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "boundary=\"([^\"]+)\"", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "boundary=\"([^\"]+)\"", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\{\\{(\\w+)\\}\\}", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\{\\{(\\w+)\\}\\}", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "/(?<package_name>[^/]+)-", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "/(?<package_name>[^/]+)-", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "plugins\\/([^\\/]+)\\/", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "plugins\\/([^\\/]+)\\/", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "#\\[Package\\('([\\w@-]+)'\\)\\]", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "#\\[Package\\('([\\w@-]+)'\\)\\]", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "<a ([^>]+)>[\\s\\S]+?<\\/a>", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "<a ([^>]+)>[\\s\\S]+?<\\/a>", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "Debian GNU/Linux (\\d+)\\.\\d+", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "Debian GNU/Linux (\\d+)\\.\\d+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "Amazon Linux (\\d+)\\.[.\\d]*", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Amazon Linux (\\d+)\\.[.\\d]*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "<ping>(\\d+)<\\/ping>\\s", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "<ping>(\\d+)<\\/ping>\\s", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "\\\\([0-9a-f]{2,6})\\s*", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "\\\\([0-9a-f]{2,6})\\s*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "HPiPAQ([A-Za-z0-9]{1,20})/\\d+\\.\\d+",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "HPiPAQ([A-Za-z0-9]{1,20})/\\d+\\.\\d+",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 8524usize,
        id: "5ca09e7304636b9c",
        pattern: "\\{\\{CODE(\\d+)\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/help/hugo_transformer.rb",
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
        index: 8507usize,
        id: "60106bfd4d479a4a",
        pattern: "\\{\\{([\\w\\.]+)\\}\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/View/StringTemplate.php",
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
        index: 3614usize,
        id: "6636c4ca36172cbd",
        pattern: "/album=(?<id>\\d+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bandcamp_tag.rb",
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
        index: 5034usize,
        id: "72e7205de845ab5a",
        pattern: "OS ([\\d_]+) like Mac OS X",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/functions.php",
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
        index: 4755usize,
        id: "812e537a94d68e70",
        pattern: "Can't locate (\\S+)\\.pm",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
        index: 6590usize,
        id: "84d3b992ee79be07",
        pattern: "\\. \\((?<contributors>.+)\\)\\n",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/tasks/changelog.rb",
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
        index: 4418usize,
        id: "92821229a931e1bb",
        pattern: "<mailto:([^>]+)>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail_sendmail.php",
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
        index: 4904usize,
        id: "9286b96aa18f7d2c",
        pattern: "INTERNALDATE \"([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 261usize,
        id: "9ac489c7bba704ff",
        pattern: "\"%%ALIAS\"\\{\"([^\"]+)\"\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Intl/Data/Util/LocaleScanner.php",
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
        index: 3374usize,
        id: "a6326387a7c616c5",
        pattern: "-\\*-(?<token>.+)-\\*-",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/magic_comment.rb",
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
        index: 5066usize,
        id: "a7ee16b59568dd22",
        pattern: "PRETTY_NAME=\\\"(.+)\\\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/task_helpers.rb",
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
        index: 4252usize,
        id: "ae284d65a1b9f4c4",
        pattern: "<([\\w._-]+)>",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/UrlRule.php",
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
        index: 4465usize,
        id: "b7390eec8b2e3015",
        pattern: "<spellresult error=\"([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/spellchecker/googie.php",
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
        index: 13912usize,
        id: "bd01bca14e8d9d79",
        pattern: "with message '(.+)' in",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/system/models/EventLog.php",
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
        index: 7379usize,
        id: "bdc90b4eb21b2ace",
        pattern: "\\[CAPABILITY ([^]]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 13762usize,
        id: "bf1aec9e8918b5c9",
        pattern: "src=\"\\/([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/Image/Parser/ImageTagSourceParser.php",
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
        index: 7419usize,
        id: "c4216ba5883daec8",
        pattern: "\\[\\[user:(\\d+)\\]\\]",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/script/import_scripts/yammer.rb",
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
        index: 13501usize,
        id: "d5ff9b0c101c0e4e",
        pattern: "jobs ([a-z\\s]+) config should implement",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/config/entry/validator.rb",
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
        index: 3647usize,
        id: "d898ba71fd60dec8",
        pattern: "/releases/download/([^/]+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 13760usize,
        id: "d8ffa00849ea96ac",
        pattern: "src=\"([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 13203usize,
        id: "da8965eafeebaaac",
        pattern: "define\\('_PS_MODE_DEV_', ([^;]+)\\);",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Adapter/Debug/DebugMode.php",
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
        index: 13116usize,
        id: "e14421f5d614e1fa",
        pattern: "boundary=\"([^\"]+)\"",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/enigma/lib/enigma_mime_message.php",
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
        index: 8511usize,
        id: "e2d68c77e017f20e",
        pattern: "\\{\\{(\\w+)\\}\\}",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/utils/variables.rs#L5",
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
        index: 3569usize,
        id: "e82206fcb3876a89",
        pattern: "/(?<package_name>[^/]+)-",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/resource_auditor.rb",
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
        index: 13648usize,
        id: "ee4be0ec0262c0a8",
        pattern: "plugins\\/([^\\/]+)\\/",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/TestRunner/Commands/SyncScreenshots.php",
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
        index: 328usize,
        id: "eecbd3879509b4e1",
        pattern: "#\\[Package\\('([\\w@-]+)'\\)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/MissingPackageAttributeInTests.php",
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
        index: 4345usize,
        id: "b8b56d682a3f035c",
        pattern: "<a ([^>]+)>[\\s\\S]+?<\\/a>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/post.php",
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
        index: 4802usize,
        id: "734b10763bfeed4c",
        pattern: "Debian GNU/Linux (\\d+)\\.\\d+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 4602usize,
        id: "e5189f922149864b",
        pattern: "Amazon Linux (\\d+)\\.[.\\d]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 4441usize,
        id: "2bdc41a168275735",
        pattern: "<ping>(\\d+)<\\/ping>\\s",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/Qstat.pm",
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
        index: 7481usize,
        id: "1b2b522ead96bec5",
        pattern: "\\\\([0-9a-f]{2,6})\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 4871usize,
        id: "e3b95ac7aeaab67b",
        pattern: "HPiPAQ([A-Za-z0-9]{1,20})/\\d+\\.\\d+",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
    fn setup_native_5ca09e7304636b9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5CA09E7304636B9C,
        GROUP_NAME,
        "count_pcre_code_d_5ca09e7304636b9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::space_run(args = (8usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::alternating(args = (10usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5ca09e7304636b9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5ca09e7304636b9c)]
    fn native_5ca09e7304636b9c(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5ca09e7304636b9c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ca09e7304636b9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5CA09E7304636B9C,
        GROUP_NAME,
        "count_rust_code_d_5ca09e7304636b9c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ca09e7304636b9c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ca09e7304636b9c)]
    fn rust_5ca09e7304636b9c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ca09e7304636b9c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ca09e7304636b9c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5CA09E7304636B9C,
        GROUP_NAME,
        "count_rust_code_d_5ca09e7304636b9c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ca09e7304636b9c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ca09e7304636b9c)]
    fn reference_5ca09e7304636b9c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ca09e7304636b9c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60106bfd4d479a4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_60106BFD4D479A4A, GROUP_NAME, "count_pcre_w_60106bfd4d479a4a")]
    #[bench::empty(args = (0usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60106bfd4d479a4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60106bfd4d479a4a)]
    fn native_60106bfd4d479a4a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60106bfd4d479a4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60106bfd4d479a4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_60106BFD4D479A4A, GROUP_NAME, "count_rust_w_60106bfd4d479a4a")]
    #[bench::empty(args = (0usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60106bfd4d479a4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60106bfd4d479a4a)]
    fn rust_60106bfd4d479a4a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60106bfd4d479a4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60106bfd4d479a4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60106BFD4D479A4A,
        GROUP_NAME,
        "count_rust_w_60106bfd4d479a4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60106bfd4d479a4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60106bfd4d479a4a)]
    fn reference_60106bfd4d479a4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60106bfd4d479a4a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6636c4ca36172cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6636C4CA36172CBD,
        GROUP_NAME,
        "count_pcre_album_id_d_6636c4ca36172cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::space_run(args = (8usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::alternating(args = (10usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6636c4ca36172cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6636c4ca36172cbd)]
    fn native_6636c4ca36172cbd(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6636c4ca36172cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6636c4ca36172cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6636C4CA36172CBD,
        GROUP_NAME,
        "count_rust_album_id_d_6636c4ca36172cbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6636c4ca36172cbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6636c4ca36172cbd)]
    fn rust_6636c4ca36172cbd(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6636c4ca36172cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6636c4ca36172cbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6636C4CA36172CBD,
        GROUP_NAME,
        "count_rust_album_id_d_6636c4ca36172cbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6636c4ca36172cbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6636c4ca36172cbd)]
    fn reference_6636c4ca36172cbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6636c4ca36172cbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_72e7205de845ab5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_72E7205DE845AB5A,
        GROUP_NAME,
        "count_pcre_os_d_like_mac_72e7205de845ab5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_72e7205de845ab5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_72e7205de845ab5a)]
    fn native_72e7205de845ab5a(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_72e7205de845ab5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_72e7205de845ab5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_72E7205DE845AB5A,
        GROUP_NAME,
        "count_rust_os_d_like_mac_72e7205de845ab5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_72e7205de845ab5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_72e7205de845ab5a)]
    fn rust_72e7205de845ab5a(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_72e7205de845ab5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_72e7205de845ab5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_72E7205DE845AB5A,
        GROUP_NAME,
        "count_rust_os_d_like_mac_72e7205de845ab5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_72e7205de845ab5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_72e7205de845ab5a)]
    fn reference_72e7205de845ab5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_72e7205de845ab5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_812e537a94d68e70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_812E537A94D68E70,
        GROUP_NAME,
        "count_rust_can_t_locate_s_812e537a94d68e70"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::space_run(args = (8usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::alternating(args = (10usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_812e537a94d68e70)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_812e537a94d68e70)]
    fn rust_812e537a94d68e70(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_812e537a94d68e70"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_812e537a94d68e70(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_812E537A94D68E70,
        GROUP_NAME,
        "count_rust_can_t_locate_s_812e537a94d68e70"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_812e537a94d68e70)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_812e537a94d68e70)]
    fn reference_812e537a94d68e70(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_812e537a94d68e70"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_84d3b992ee79be07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_84D3B992EE79BE07,
        GROUP_NAME,
        "count_rust_contributors_n_84d3b992ee79be07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_84d3b992ee79be07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_84d3b992ee79be07)]
    fn rust_84d3b992ee79be07(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_84d3b992ee79be07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_84d3b992ee79be07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_84D3B992EE79BE07,
        GROUP_NAME,
        "count_rust_contributors_n_84d3b992ee79be07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_84d3b992ee79be07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_84d3b992ee79be07)]
    fn reference_84d3b992ee79be07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_84d3b992ee79be07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_92821229a931e1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_92821229A931E1BB,
        GROUP_NAME,
        "count_rust_mailto_92821229a931e1bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_92821229a931e1bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_92821229a931e1bb)]
    fn rust_92821229a931e1bb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_92821229a931e1bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_92821229a931e1bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_92821229A931E1BB,
        GROUP_NAME,
        "count_rust_mailto_92821229a931e1bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_92821229a931e1bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_92821229a931e1bb)]
    fn reference_92821229a931e1bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_92821229a931e1bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9286b96aa18f7d2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9286B96AA18F7D2C,
        GROUP_NAME,
        "count_rust_internaldate_9286b96aa18f7d2c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9286b96aa18f7d2c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9286b96aa18f7d2c)]
    fn rust_9286b96aa18f7d2c(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9286b96aa18f7d2c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9286b96aa18f7d2c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9286B96AA18F7D2C,
        GROUP_NAME,
        "count_rust_internaldate_9286b96aa18f7d2c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9286b96aa18f7d2c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9286b96aa18f7d2c)]
    fn reference_9286b96aa18f7d2c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9286b96aa18f7d2c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ac489c7bba704ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_9AC489C7BBA704FF, GROUP_NAME, "count_rust_alias_9ac489c7bba704ff")]
    #[bench::empty(args = (0usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ac489c7bba704ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ac489c7bba704ff)]
    fn rust_9ac489c7bba704ff(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ac489c7bba704ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ac489c7bba704ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AC489C7BBA704FF,
        GROUP_NAME,
        "count_rust_alias_9ac489c7bba704ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ac489c7bba704ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ac489c7bba704ff)]
    fn reference_9ac489c7bba704ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ac489c7bba704ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6326387a7c616c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_A6326387A7C616C5, GROUP_NAME, "count_rust_token_a6326387a7c616c5")]
    #[bench::empty(args = (0usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6326387a7c616c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6326387a7c616c5)]
    fn rust_a6326387a7c616c5(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6326387a7c616c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6326387a7c616c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6326387A7C616C5,
        GROUP_NAME,
        "count_rust_token_a6326387a7c616c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6326387a7c616c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6326387a7c616c5)]
    fn reference_a6326387a7c616c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6326387a7c616c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7ee16b59568dd22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7EE16B59568DD22,
        GROUP_NAME,
        "count_rust_pretty_name_a7ee16b59568dd22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7ee16b59568dd22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7ee16b59568dd22)]
    fn rust_a7ee16b59568dd22(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7ee16b59568dd22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7ee16b59568dd22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7EE16B59568DD22,
        GROUP_NAME,
        "count_rust_pretty_name_a7ee16b59568dd22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7ee16b59568dd22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7ee16b59568dd22)]
    fn reference_a7ee16b59568dd22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7ee16b59568dd22"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae284d65a1b9f4c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AE284D65A1B9F4C4, GROUP_NAME, "count_pcre_w_ae284d65a1b9f4c4")]
    #[bench::empty(args = (0usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae284d65a1b9f4c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae284d65a1b9f4c4)]
    fn native_ae284d65a1b9f4c4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae284d65a1b9f4c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae284d65a1b9f4c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AE284D65A1B9F4C4, GROUP_NAME, "count_rust_w_ae284d65a1b9f4c4")]
    #[bench::empty(args = (0usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae284d65a1b9f4c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae284d65a1b9f4c4)]
    fn rust_ae284d65a1b9f4c4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae284d65a1b9f4c4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae284d65a1b9f4c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE284D65A1B9F4C4,
        GROUP_NAME,
        "count_rust_w_ae284d65a1b9f4c4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae284d65a1b9f4c4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae284d65a1b9f4c4)]
    fn reference_ae284d65a1b9f4c4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae284d65a1b9f4c4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7390eec8b2e3015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7390EEC8B2E3015,
        GROUP_NAME,
        "count_rust_spellresult_error_b7390eec8b2e3015"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7390eec8b2e3015)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7390eec8b2e3015)]
    fn rust_b7390eec8b2e3015(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7390eec8b2e3015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7390eec8b2e3015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7390EEC8B2E3015,
        GROUP_NAME,
        "count_rust_spellresult_error_b7390eec8b2e3015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7390eec8b2e3015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7390eec8b2e3015)]
    fn reference_b7390eec8b2e3015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7390eec8b2e3015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bd01bca14e8d9d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BD01BCA14E8D9D79,
        GROUP_NAME,
        "count_rust_with_message_in_bd01bca14e8d9d79"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bd01bca14e8d9d79)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bd01bca14e8d9d79)]
    fn rust_bd01bca14e8d9d79(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bd01bca14e8d9d79"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bd01bca14e8d9d79(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BD01BCA14E8D9D79,
        GROUP_NAME,
        "count_rust_with_message_in_bd01bca14e8d9d79"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bd01bca14e8d9d79)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bd01bca14e8d9d79)]
    fn reference_bd01bca14e8d9d79(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bd01bca14e8d9d79"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bdc90b4eb21b2ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BDC90B4EB21B2ACE,
        GROUP_NAME,
        "count_rust_capability_bdc90b4eb21b2ace"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bdc90b4eb21b2ace)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bdc90b4eb21b2ace)]
    fn rust_bdc90b4eb21b2ace(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bdc90b4eb21b2ace"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bdc90b4eb21b2ace(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BDC90B4EB21B2ACE,
        GROUP_NAME,
        "count_rust_capability_bdc90b4eb21b2ace"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bdc90b4eb21b2ace)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bdc90b4eb21b2ace)]
    fn reference_bdc90b4eb21b2ace(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bdc90b4eb21b2ace"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf1aec9e8918b5c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BF1AEC9E8918B5C9, GROUP_NAME, "count_rust_src_bf1aec9e8918b5c9")]
    #[bench::empty(args = (0usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf1aec9e8918b5c9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf1aec9e8918b5c9)]
    fn rust_bf1aec9e8918b5c9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf1aec9e8918b5c9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf1aec9e8918b5c9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF1AEC9E8918B5C9,
        GROUP_NAME,
        "count_rust_src_bf1aec9e8918b5c9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf1aec9e8918b5c9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf1aec9e8918b5c9)]
    fn reference_bf1aec9e8918b5c9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf1aec9e8918b5c9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4216ba5883daec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4216BA5883DAEC8,
        GROUP_NAME,
        "count_pcre_user_d_c4216ba5883daec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4216ba5883daec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4216ba5883daec8)]
    fn native_c4216ba5883daec8(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4216ba5883daec8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4216ba5883daec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4216BA5883DAEC8,
        GROUP_NAME,
        "count_rust_user_d_c4216ba5883daec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4216ba5883daec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4216ba5883daec8)]
    fn rust_c4216ba5883daec8(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4216ba5883daec8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4216ba5883daec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4216BA5883DAEC8,
        GROUP_NAME,
        "count_rust_user_d_c4216ba5883daec8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4216ba5883daec8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4216ba5883daec8)]
    fn reference_c4216ba5883daec8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4216ba5883daec8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5ff9b0c101c0e4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5FF9B0C101C0E4E,
        GROUP_NAME,
        "count_rust_jobs_a_z_s_d5ff9b0c101c0e4e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5ff9b0c101c0e4e)]
    fn rust_d5ff9b0c101c0e4e(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5ff9b0c101c0e4e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5ff9b0c101c0e4e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5FF9B0C101C0E4E,
        GROUP_NAME,
        "count_rust_jobs_a_z_s_d5ff9b0c101c0e4e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5ff9b0c101c0e4e)]
    fn reference_d5ff9b0c101c0e4e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5ff9b0c101c0e4e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d898ba71fd60dec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D898BA71FD60DEC8,
        GROUP_NAME,
        "count_rust_releases_download_d898ba71fd60dec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d898ba71fd60dec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d898ba71fd60dec8)]
    fn rust_d898ba71fd60dec8(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d898ba71fd60dec8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d898ba71fd60dec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D898BA71FD60DEC8,
        GROUP_NAME,
        "count_rust_releases_download_d898ba71fd60dec8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d898ba71fd60dec8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d898ba71fd60dec8)]
    fn reference_d898ba71fd60dec8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d898ba71fd60dec8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d8ffa00849ea96ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D8FFA00849EA96AC, GROUP_NAME, "count_rust_src_d8ffa00849ea96ac")]
    #[bench::empty(args = (0usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d8ffa00849ea96ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d8ffa00849ea96ac)]
    fn rust_d8ffa00849ea96ac(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d8ffa00849ea96ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d8ffa00849ea96ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D8FFA00849EA96AC,
        GROUP_NAME,
        "count_rust_src_d8ffa00849ea96ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d8ffa00849ea96ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d8ffa00849ea96ac)]
    fn reference_d8ffa00849ea96ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d8ffa00849ea96ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da8965eafeebaaac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA8965EAFEEBAAAC,
        GROUP_NAME,
        "count_rust_define_ps_mode_dev_da8965eafeebaaac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da8965eafeebaaac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da8965eafeebaaac)]
    fn rust_da8965eafeebaaac(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da8965eafeebaaac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da8965eafeebaaac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA8965EAFEEBAAAC,
        GROUP_NAME,
        "count_rust_define_ps_mode_dev_da8965eafeebaaac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da8965eafeebaaac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da8965eafeebaaac)]
    fn reference_da8965eafeebaaac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da8965eafeebaaac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e14421f5d614e1fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E14421F5D614E1FA,
        GROUP_NAME,
        "count_rust_boundary_e14421f5d614e1fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e14421f5d614e1fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e14421f5d614e1fa)]
    fn rust_e14421f5d614e1fa(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e14421f5d614e1fa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e14421f5d614e1fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E14421F5D614E1FA,
        GROUP_NAME,
        "count_rust_boundary_e14421f5d614e1fa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e14421f5d614e1fa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e14421f5d614e1fa)]
    fn reference_e14421f5d614e1fa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e14421f5d614e1fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e2d68c77e017f20e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E2D68C77E017F20E, GROUP_NAME, "count_pcre_w_e2d68c77e017f20e")]
    #[bench::empty(args = (0usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e2d68c77e017f20e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e2d68c77e017f20e)]
    fn native_e2d68c77e017f20e(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e2d68c77e017f20e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e2d68c77e017f20e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E2D68C77E017F20E, GROUP_NAME, "count_rust_w_e2d68c77e017f20e")]
    #[bench::empty(args = (0usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e2d68c77e017f20e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e2d68c77e017f20e)]
    fn rust_e2d68c77e017f20e(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e2d68c77e017f20e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e2d68c77e017f20e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E2D68C77E017F20E,
        GROUP_NAME,
        "count_rust_w_e2d68c77e017f20e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e2d68c77e017f20e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e2d68c77e017f20e)]
    fn reference_e2d68c77e017f20e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e2d68c77e017f20e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e82206fcb3876a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E82206FCB3876A89,
        GROUP_NAME,
        "count_pcre_package_name_e82206fcb3876a89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::space_run(args = (8usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::alternating(args = (10usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e82206fcb3876a89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e82206fcb3876a89)]
    fn native_e82206fcb3876a89(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e82206fcb3876a89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e82206fcb3876a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E82206FCB3876A89,
        GROUP_NAME,
        "count_rust_package_name_e82206fcb3876a89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e82206fcb3876a89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e82206fcb3876a89)]
    fn rust_e82206fcb3876a89(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e82206fcb3876a89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e82206fcb3876a89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E82206FCB3876A89,
        GROUP_NAME,
        "count_rust_package_name_e82206fcb3876a89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e82206fcb3876a89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e82206fcb3876a89)]
    fn reference_e82206fcb3876a89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e82206fcb3876a89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ee4be0ec0262c0a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EE4BE0EC0262C0A8,
        GROUP_NAME,
        "count_rust_plugins_ee4be0ec0262c0a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ee4be0ec0262c0a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ee4be0ec0262c0a8)]
    fn rust_ee4be0ec0262c0a8(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ee4be0ec0262c0a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ee4be0ec0262c0a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EE4BE0EC0262C0A8,
        GROUP_NAME,
        "count_rust_plugins_ee4be0ec0262c0a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ee4be0ec0262c0a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ee4be0ec0262c0a8)]
    fn reference_ee4be0ec0262c0a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ee4be0ec0262c0a8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eecbd3879509b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EECBD3879509B4E1,
        GROUP_NAME,
        "count_pcre_package_w_eecbd3879509b4e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eecbd3879509b4e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eecbd3879509b4e1)]
    fn native_eecbd3879509b4e1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eecbd3879509b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eecbd3879509b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EECBD3879509B4E1,
        GROUP_NAME,
        "count_rust_package_w_eecbd3879509b4e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eecbd3879509b4e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eecbd3879509b4e1)]
    fn rust_eecbd3879509b4e1(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eecbd3879509b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eecbd3879509b4e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EECBD3879509B4E1,
        GROUP_NAME,
        "count_rust_package_w_eecbd3879509b4e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eecbd3879509b4e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eecbd3879509b4e1)]
    fn reference_eecbd3879509b4e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eecbd3879509b4e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8b56d682a3f035c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8B56D682A3F035C,
        GROUP_NAME,
        "count_rust_a_s_s_a_b8b56d682a3f035c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8b56d682a3f035c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8b56d682a3f035c)]
    fn rust_b8b56d682a3f035c(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8b56d682a3f035c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8b56d682a3f035c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8B56D682A3F035C,
        GROUP_NAME,
        "count_rust_a_s_s_a_b8b56d682a3f035c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8b56d682a3f035c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8b56d682a3f035c)]
    fn reference_b8b56d682a3f035c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8b56d682a3f035c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_734b10763bfeed4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_734B10763BFEED4C,
        GROUP_NAME,
        "count_pcre_debian_gnu_linux_d_734b10763bfeed4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::space_run(args = (8usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::alternating(args = (10usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_734b10763bfeed4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_734b10763bfeed4c)]
    fn native_734b10763bfeed4c(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_734b10763bfeed4c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_734b10763bfeed4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_734B10763BFEED4C,
        GROUP_NAME,
        "count_rust_debian_gnu_linux_d_734b10763bfeed4c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_734b10763bfeed4c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_734b10763bfeed4c)]
    fn rust_734b10763bfeed4c(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_734b10763bfeed4c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_734b10763bfeed4c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_734B10763BFEED4C,
        GROUP_NAME,
        "count_rust_debian_gnu_linux_d_734b10763bfeed4c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_734b10763bfeed4c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_734b10763bfeed4c)]
    fn reference_734b10763bfeed4c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_734b10763bfeed4c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5189f922149864b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5189F922149864B,
        GROUP_NAME,
        "count_pcre_amazon_linux_d_d_e5189f922149864b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5189f922149864b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5189f922149864b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5189f922149864b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5189f922149864b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5189f922149864b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5189f922149864b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5189f922149864b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5189f922149864b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5189f922149864b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5189f922149864b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5189f922149864b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5189f922149864b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5189f922149864b)]
    fn native_e5189f922149864b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5189f922149864b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5189f922149864b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5189F922149864B,
        GROUP_NAME,
        "count_rust_amazon_linux_d_d_e5189f922149864b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5189f922149864b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5189f922149864b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5189f922149864b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5189f922149864b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5189f922149864b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5189f922149864b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5189f922149864b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5189f922149864b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5189f922149864b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5189f922149864b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5189f922149864b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5189f922149864b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5189f922149864b)]
    fn rust_e5189f922149864b(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5189f922149864b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5189f922149864b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5189F922149864B,
        GROUP_NAME,
        "count_rust_amazon_linux_d_d_e5189f922149864b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5189f922149864b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5189f922149864b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5189f922149864b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5189f922149864b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5189f922149864b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5189f922149864b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5189f922149864b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5189f922149864b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5189f922149864b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5189f922149864b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5189f922149864b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5189f922149864b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5189f922149864b)]
    fn reference_e5189f922149864b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5189f922149864b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bdc41a168275735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BDC41A168275735,
        GROUP_NAME,
        "count_pcre_ping_d_ping_s_2bdc41a168275735"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bdc41a168275735)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bdc41a168275735)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bdc41a168275735)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bdc41a168275735)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bdc41a168275735)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bdc41a168275735)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bdc41a168275735)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bdc41a168275735)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bdc41a168275735)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bdc41a168275735)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bdc41a168275735)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bdc41a168275735)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bdc41a168275735)]
    fn native_2bdc41a168275735(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bdc41a168275735"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2bdc41a168275735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2BDC41A168275735,
        GROUP_NAME,
        "count_rust_ping_d_ping_s_2bdc41a168275735"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2bdc41a168275735)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2bdc41a168275735)]
    fn rust_2bdc41a168275735(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2bdc41a168275735"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2bdc41a168275735(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2BDC41A168275735,
        GROUP_NAME,
        "count_rust_ping_d_ping_s_2bdc41a168275735"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2bdc41a168275735)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2bdc41a168275735)]
    fn reference_2bdc41a168275735(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2bdc41a168275735"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b2b522ead96bec5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B2B522EAD96BEC5,
        GROUP_NAME,
        "count_pcre_0_9a_f_2_1b2b522ead96bec5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b2b522ead96bec5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b2b522ead96bec5)]
    fn native_1b2b522ead96bec5(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b2b522ead96bec5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b2b522ead96bec5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B2B522EAD96BEC5,
        GROUP_NAME,
        "count_rust_0_9a_f_2_1b2b522ead96bec5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b2b522ead96bec5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b2b522ead96bec5)]
    fn rust_1b2b522ead96bec5(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b2b522ead96bec5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b2b522ead96bec5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B2B522EAD96BEC5,
        GROUP_NAME,
        "count_rust_0_9a_f_2_1b2b522ead96bec5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b2b522ead96bec5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b2b522ead96bec5)]
    fn reference_1b2b522ead96bec5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b2b522ead96bec5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3b95ac7aeaab67b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3B95AC7AEAAB67B,
        GROUP_NAME,
        "count_pcre_hpipaq_a_za_z0_e3b95ac7aeaab67b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3b95ac7aeaab67b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3b95ac7aeaab67b)]
    fn native_e3b95ac7aeaab67b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3b95ac7aeaab67b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3b95ac7aeaab67b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3B95AC7AEAAB67B,
        GROUP_NAME,
        "count_rust_hpipaq_a_za_z0_e3b95ac7aeaab67b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3b95ac7aeaab67b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3b95ac7aeaab67b)]
    fn rust_e3b95ac7aeaab67b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3b95ac7aeaab67b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3b95ac7aeaab67b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3B95AC7AEAAB67B,
        GROUP_NAME,
        "count_rust_hpipaq_a_za_z0_e3b95ac7aeaab67b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3b95ac7aeaab67b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3b95ac7aeaab67b)]
    fn reference_e3b95ac7aeaab67b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3b95ac7aeaab67b"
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
                criterion::BenchmarkId::new(NATIVE_5CA09E7304636B9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5ca09e7304636b9c(regime);
                    bencher.iter(|| native_5ca09e7304636b9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5CA09E7304636B9C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ca09e7304636b9c(regime);
                    bencher.iter(|| rust_5ca09e7304636b9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5CA09E7304636B9C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ca09e7304636b9c(regime);
                    bencher.iter(|| reference_5ca09e7304636b9c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60106BFD4D479A4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60106bfd4d479a4a(regime);
                    bencher.iter(|| native_60106bfd4d479a4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60106BFD4D479A4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60106bfd4d479a4a(regime);
                    bencher.iter(|| rust_60106bfd4d479a4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60106BFD4D479A4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60106bfd4d479a4a(regime);
                    bencher.iter(|| reference_60106bfd4d479a4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6636C4CA36172CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6636c4ca36172cbd(regime);
                    bencher.iter(|| native_6636c4ca36172cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6636C4CA36172CBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6636c4ca36172cbd(regime);
                    bencher.iter(|| rust_6636c4ca36172cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6636C4CA36172CBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6636c4ca36172cbd(regime);
                    bencher.iter(|| reference_6636c4ca36172cbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_72E7205DE845AB5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_72e7205de845ab5a(regime);
                    bencher.iter(|| native_72e7205de845ab5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_72E7205DE845AB5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_72e7205de845ab5a(regime);
                    bencher.iter(|| rust_72e7205de845ab5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_72E7205DE845AB5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_72e7205de845ab5a(regime);
                    bencher.iter(|| reference_72e7205de845ab5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_812E537A94D68E70.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_812e537a94d68e70(regime);
                    bencher.iter(|| rust_812e537a94d68e70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_812E537A94D68E70.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_812e537a94d68e70(regime);
                    bencher.iter(|| reference_812e537a94d68e70(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_84D3B992EE79BE07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_84d3b992ee79be07(regime);
                    bencher.iter(|| rust_84d3b992ee79be07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_84D3B992EE79BE07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_84d3b992ee79be07(regime);
                    bencher.iter(|| reference_84d3b992ee79be07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_92821229A931E1BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_92821229a931e1bb(regime);
                    bencher.iter(|| rust_92821229a931e1bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_92821229A931E1BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_92821229a931e1bb(regime);
                    bencher.iter(|| reference_92821229a931e1bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9286B96AA18F7D2C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9286b96aa18f7d2c(regime);
                    bencher.iter(|| rust_9286b96aa18f7d2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9286B96AA18F7D2C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9286b96aa18f7d2c(regime);
                    bencher.iter(|| reference_9286b96aa18f7d2c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AC489C7BBA704FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ac489c7bba704ff(regime);
                    bencher.iter(|| rust_9ac489c7bba704ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AC489C7BBA704FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ac489c7bba704ff(regime);
                    bencher.iter(|| reference_9ac489c7bba704ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6326387A7C616C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6326387a7c616c5(regime);
                    bencher.iter(|| rust_a6326387a7c616c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6326387A7C616C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6326387a7c616c5(regime);
                    bencher.iter(|| reference_a6326387a7c616c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7EE16B59568DD22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7ee16b59568dd22(regime);
                    bencher.iter(|| rust_a7ee16b59568dd22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7EE16B59568DD22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7ee16b59568dd22(regime);
                    bencher.iter(|| reference_a7ee16b59568dd22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE284D65A1B9F4C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae284d65a1b9f4c4(regime);
                    bencher.iter(|| native_ae284d65a1b9f4c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE284D65A1B9F4C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae284d65a1b9f4c4(regime);
                    bencher.iter(|| rust_ae284d65a1b9f4c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE284D65A1B9F4C4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae284d65a1b9f4c4(regime);
                    bencher.iter(|| reference_ae284d65a1b9f4c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7390EEC8B2E3015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7390eec8b2e3015(regime);
                    bencher.iter(|| rust_b7390eec8b2e3015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7390EEC8B2E3015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7390eec8b2e3015(regime);
                    bencher.iter(|| reference_b7390eec8b2e3015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BD01BCA14E8D9D79.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bd01bca14e8d9d79(regime);
                    bencher.iter(|| rust_bd01bca14e8d9d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BD01BCA14E8D9D79.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bd01bca14e8d9d79(regime);
                    bencher.iter(|| reference_bd01bca14e8d9d79(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BDC90B4EB21B2ACE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bdc90b4eb21b2ace(regime);
                    bencher.iter(|| rust_bdc90b4eb21b2ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BDC90B4EB21B2ACE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bdc90b4eb21b2ace(regime);
                    bencher.iter(|| reference_bdc90b4eb21b2ace(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF1AEC9E8918B5C9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf1aec9e8918b5c9(regime);
                    bencher.iter(|| rust_bf1aec9e8918b5c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF1AEC9E8918B5C9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf1aec9e8918b5c9(regime);
                    bencher.iter(|| reference_bf1aec9e8918b5c9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4216BA5883DAEC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4216ba5883daec8(regime);
                    bencher.iter(|| native_c4216ba5883daec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4216BA5883DAEC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4216ba5883daec8(regime);
                    bencher.iter(|| rust_c4216ba5883daec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4216BA5883DAEC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4216ba5883daec8(regime);
                    bencher.iter(|| reference_c4216ba5883daec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5FF9B0C101C0E4E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5ff9b0c101c0e4e(regime);
                    bencher.iter(|| rust_d5ff9b0c101c0e4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5FF9B0C101C0E4E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5ff9b0c101c0e4e(regime);
                    bencher.iter(|| reference_d5ff9b0c101c0e4e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D898BA71FD60DEC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d898ba71fd60dec8(regime);
                    bencher.iter(|| rust_d898ba71fd60dec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D898BA71FD60DEC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d898ba71fd60dec8(regime);
                    bencher.iter(|| reference_d898ba71fd60dec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D8FFA00849EA96AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d8ffa00849ea96ac(regime);
                    bencher.iter(|| rust_d8ffa00849ea96ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D8FFA00849EA96AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d8ffa00849ea96ac(regime);
                    bencher.iter(|| reference_d8ffa00849ea96ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA8965EAFEEBAAAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da8965eafeebaaac(regime);
                    bencher.iter(|| rust_da8965eafeebaaac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA8965EAFEEBAAAC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da8965eafeebaaac(regime);
                    bencher.iter(|| reference_da8965eafeebaaac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E14421F5D614E1FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e14421f5d614e1fa(regime);
                    bencher.iter(|| rust_e14421f5d614e1fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E14421F5D614E1FA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e14421f5d614e1fa(regime);
                    bencher.iter(|| reference_e14421f5d614e1fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E2D68C77E017F20E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e2d68c77e017f20e(regime);
                    bencher.iter(|| native_e2d68c77e017f20e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E2D68C77E017F20E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e2d68c77e017f20e(regime);
                    bencher.iter(|| rust_e2d68c77e017f20e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E2D68C77E017F20E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e2d68c77e017f20e(regime);
                    bencher.iter(|| reference_e2d68c77e017f20e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E82206FCB3876A89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e82206fcb3876a89(regime);
                    bencher.iter(|| native_e82206fcb3876a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E82206FCB3876A89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e82206fcb3876a89(regime);
                    bencher.iter(|| rust_e82206fcb3876a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E82206FCB3876A89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e82206fcb3876a89(regime);
                    bencher.iter(|| reference_e82206fcb3876a89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EE4BE0EC0262C0A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ee4be0ec0262c0a8(regime);
                    bencher.iter(|| rust_ee4be0ec0262c0a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EE4BE0EC0262C0A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ee4be0ec0262c0a8(regime);
                    bencher.iter(|| reference_ee4be0ec0262c0a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EECBD3879509B4E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eecbd3879509b4e1(regime);
                    bencher.iter(|| native_eecbd3879509b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EECBD3879509B4E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eecbd3879509b4e1(regime);
                    bencher.iter(|| rust_eecbd3879509b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EECBD3879509B4E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eecbd3879509b4e1(regime);
                    bencher.iter(|| reference_eecbd3879509b4e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8B56D682A3F035C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8b56d682a3f035c(regime);
                    bencher.iter(|| rust_b8b56d682a3f035c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8B56D682A3F035C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8b56d682a3f035c(regime);
                    bencher.iter(|| reference_b8b56d682a3f035c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_734B10763BFEED4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_734b10763bfeed4c(regime);
                    bencher.iter(|| native_734b10763bfeed4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_734B10763BFEED4C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_734b10763bfeed4c(regime);
                    bencher.iter(|| rust_734b10763bfeed4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_734B10763BFEED4C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_734b10763bfeed4c(regime);
                    bencher.iter(|| reference_734b10763bfeed4c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5189F922149864B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5189f922149864b(regime);
                    bencher.iter(|| native_e5189f922149864b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5189F922149864B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5189f922149864b(regime);
                    bencher.iter(|| rust_e5189f922149864b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5189F922149864B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5189f922149864b(regime);
                    bencher.iter(|| reference_e5189f922149864b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BDC41A168275735.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bdc41a168275735(regime);
                    bencher.iter(|| native_2bdc41a168275735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2BDC41A168275735.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2bdc41a168275735(regime);
                    bencher.iter(|| rust_2bdc41a168275735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2BDC41A168275735.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2bdc41a168275735(regime);
                    bencher.iter(|| reference_2bdc41a168275735(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B2B522EAD96BEC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b2b522ead96bec5(regime);
                    bencher.iter(|| native_1b2b522ead96bec5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B2B522EAD96BEC5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b2b522ead96bec5(regime);
                    bencher.iter(|| rust_1b2b522ead96bec5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B2B522EAD96BEC5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b2b522ead96bec5(regime);
                    bencher.iter(|| reference_1b2b522ead96bec5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3B95AC7AEAAB67B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3b95ac7aeaab67b(regime);
                    bencher.iter(|| native_e3b95ac7aeaab67b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3B95AC7AEAAB67B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3b95ac7aeaab67b(regime);
                    bencher.iter(|| rust_e3b95ac7aeaab67b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3B95AC7AEAAB67B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3b95ac7aeaab67b(regime);
                    bencher.iter(|| reference_e3b95ac7aeaab67b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_5CA09E7304636B9C , RUST_5CA09E7304636B9C , REFERENCE_5CA09E7304636B9C , NATIVE_60106BFD4D479A4A , RUST_60106BFD4D479A4A , REFERENCE_60106BFD4D479A4A , NATIVE_6636C4CA36172CBD , RUST_6636C4CA36172CBD , REFERENCE_6636C4CA36172CBD , NATIVE_72E7205DE845AB5A , RUST_72E7205DE845AB5A , REFERENCE_72E7205DE845AB5A , RUST_812E537A94D68E70 , REFERENCE_812E537A94D68E70 , RUST_84D3B992EE79BE07 , REFERENCE_84D3B992EE79BE07 , RUST_92821229A931E1BB , REFERENCE_92821229A931E1BB , RUST_9286B96AA18F7D2C , REFERENCE_9286B96AA18F7D2C , RUST_9AC489C7BBA704FF , REFERENCE_9AC489C7BBA704FF , RUST_A6326387A7C616C5 , REFERENCE_A6326387A7C616C5 , RUST_A7EE16B59568DD22 , REFERENCE_A7EE16B59568DD22 , NATIVE_AE284D65A1B9F4C4 , RUST_AE284D65A1B9F4C4 , REFERENCE_AE284D65A1B9F4C4 , RUST_B7390EEC8B2E3015 , REFERENCE_B7390EEC8B2E3015 , RUST_BD01BCA14E8D9D79 , REFERENCE_BD01BCA14E8D9D79 , RUST_BDC90B4EB21B2ACE , REFERENCE_BDC90B4EB21B2ACE , RUST_BF1AEC9E8918B5C9 , REFERENCE_BF1AEC9E8918B5C9 , NATIVE_C4216BA5883DAEC8 , RUST_C4216BA5883DAEC8 , REFERENCE_C4216BA5883DAEC8 , RUST_D5FF9B0C101C0E4E , REFERENCE_D5FF9B0C101C0E4E , RUST_D898BA71FD60DEC8 , REFERENCE_D898BA71FD60DEC8 , RUST_D8FFA00849EA96AC , REFERENCE_D8FFA00849EA96AC , RUST_DA8965EAFEEBAAAC , REFERENCE_DA8965EAFEEBAAAC , RUST_E14421F5D614E1FA , REFERENCE_E14421F5D614E1FA , NATIVE_E2D68C77E017F20E , RUST_E2D68C77E017F20E , REFERENCE_E2D68C77E017F20E , NATIVE_E82206FCB3876A89 , RUST_E82206FCB3876A89 , REFERENCE_E82206FCB3876A89 , RUST_EE4BE0EC0262C0A8 , REFERENCE_EE4BE0EC0262C0A8 , NATIVE_EECBD3879509B4E1 , RUST_EECBD3879509B4E1 , REFERENCE_EECBD3879509B4E1 , RUST_B8B56D682A3F035C , REFERENCE_B8B56D682A3F035C , NATIVE_734B10763BFEED4C , RUST_734B10763BFEED4C , REFERENCE_734B10763BFEED4C , NATIVE_E5189F922149864B , RUST_E5189F922149864B , REFERENCE_E5189F922149864B , NATIVE_2BDC41A168275735 , RUST_2BDC41A168275735 , REFERENCE_2BDC41A168275735 , NATIVE_1B2B522EAD96BEC5 , RUST_1B2B522EAD96BEC5 , REFERENCE_1B2B522EAD96BEC5 , NATIVE_E3B95AC7AEAAB67B , RUST_E3B95AC7AEAAB67B , REFERENCE_E3B95AC7AEAAB67B] , } , } ,);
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
