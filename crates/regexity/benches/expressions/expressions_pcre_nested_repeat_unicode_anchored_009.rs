//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_anchored_009";
regexity::regex!(Native0, "/toolbar/subtrees/[^/]+(/[^/]+)?$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "/toolbar/subtrees/[^/]+(/[^/]+)?$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "github\\.com/.+/(?:zip|tar)ball/(?:v|\\w+-)?((?:\\d+[._-])+\\d*)$",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "github\\.com/.+/(?:zip|tar)ball/(?:v|\\w+-)?((?:\\d+[._-])+\\d*)$",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\.(\\d+\\.)?tar\\.gz$", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\.(\\d+\\.)?tar\\.gz$", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "/Resources/config/services(?:_[^/]*)?\\.xml$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "/Resources/config/services(?:_[^/]*)?\\.xml$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "/Resources/config/services(?:_[^/]*)?\\.php$",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "/Resources/config/services(?:_[^/]*)?\\.php$",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "https?://(?:www\\.)?share\\.descript\\.com/view/(?<share_id>[a-zA-Z0-9]+)(?:[/?#].*)?$",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "https?://(?:www\\.)?share\\.descript\\.com/view/(?<share_id>[a-zA-Z0-9]+)(?:[/?#].*)?$",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "https://(?:www\\.)?loom\\.com/(?:share|embed)/(?<video_id>[a-zA-Z0-9]+)(?:\\?[\\w=-]+)?$",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "https://(?:www\\.)?loom\\.com/(?:share|embed)/(?<video_id>[a-zA-Z0-9]+)(?:\\?[\\w=-]+)?$",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "sharing_group_id.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "sharing_group_id.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "event_id.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "event_id.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "distribution.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "distribution.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "uuid.\\(\\).\\=\\>.\\(([0-9a-f\\-]+)?\\)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "uuid.\\(\\).\\=\\>.\\(([0-9a-f\\-]+)?\\)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "(?:[^\\\\]|^)(?:\\\\{2})*([$]\\{?|\\z)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "(?:[^\\\\]|^)(?:\\\\{2})*([$]\\{?|\\z)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?:[^\\\\]|^)(?:\\\\{2})*(\"|[$]\\{?)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?:[^\\\\]|^)(?:\\\\{2})*(\"|[$]\\{?)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "(?:[^\\\\]|^)(?:\\\\{2})*'", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "(?:[^\\\\]|^)(?:\\\\{2})*'", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(?:[ \\t]*(?:\\#.*)?(?:\\z|[\\r\\n]))+",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(?:[ \\t]*(?:\\#.*)?(?:\\z|[\\r\\n]))+",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "(?:[ \\t\\r\\n]|\\z|\\#.*?(?:\\z|[\\r\\n]))+",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "(?:[ \\t\\r\\n]|\\z|\\#.*?(?:\\z|[\\r\\n]))+",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "(?:[ \\t\\r\\n]|\\z|\\#.*?(?:\\z|[\\r\\n]))*",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "(?:[ \\t\\r\\n]|\\z|\\#.*?(?:\\z|[\\r\\n]))*",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^<\\s*(/\\s*)?([a-zA-Z0-9\\-]+)\\s*([^>]*)>?|(<!--.*?-->)$",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^<\\s*(/\\s*)?([a-zA-Z0-9\\-]+)\\s*([^>]*)>?|(<!--.*?-->)$",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^<\\?(?:php)?|\\?>\\s*+$", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^<\\?(?:php)?|\\?>\\s*+$", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
static ENTRIES: [support::Entry; 19usize] = [
    support::Entry {
        local: 0usize,
        index: 3669usize,
        id: "d330c10189573e5f",
        pattern: "/toolbar/subtrees/[^/]+(/[^/]+)?$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/toolbar/src/PageCache/AllowToolbarPath.php",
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
        index: 13334usize,
        id: "99243132b0fb0dcd",
        pattern: "github\\.com/.+/(?:zip|tar)ball/(?:v|\\w+-)?((?:\\d+[._-])+\\d*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
        index: 6631usize,
        id: "87d98770121ca9b0",
        pattern: "\\.(\\d+\\.)?tar\\.gz$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/utils/bottles.rb",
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
        index: 3594usize,
        id: "9af3d62a02f4cf47",
        pattern: "/Resources/config/services(?:_[^/]*)?\\.xml$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/PHPStan/Rules/ServiceDefinitionRule.php",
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
        index: 3593usize,
        id: "f7cce6e785095d74",
        pattern: "/Resources/config/services(?:_[^/]*)?\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/MissingUnitTests.php",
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
        index: 13416usize,
        id: "94495ac5019443e2",
        pattern: "https?://(?:www\\.)?share\\.descript\\.com/view/(?<share_id>[a-zA-Z0-9]+)(?:[/?#].*)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/descript_tag.rb",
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
        index: 13378usize,
        id: "6ca70e8f9188f40a",
        pattern: "https://(?:www\\.)?loom\\.com/(?:share|embed)/(?<video_id>[a-zA-Z0-9]+)(?:\\?[\\w=-]+)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/loom_tag.rb",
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
        index: 13740usize,
        id: "41e72bd54ed20c29",
        pattern: "sharing_group_id.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/ObjectsController.php",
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
        index: 13251usize,
        id: "59dae4bfbe50eb71",
        pattern: "event_id.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/ObjectsController.php",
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
        index: 13214usize,
        id: "a7df9c76b2943813",
        pattern: "distribution.\\(\\).\\=\\>.\\(([0-9]+)?\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/ObjectsController.php",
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
        index: 13864usize,
        id: "c8f453c1e428477b",
        pattern: "uuid.\\(\\).\\=\\>.\\(([0-9a-f\\-]+)?\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/ObjectsController.php",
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
        index: 947usize,
        id: "3dcdc7e047331460",
        pattern: "(?:[^\\\\]|^)(?:\\\\{2})*([$]\\{?|\\z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/slurp_support.rb",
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
        index: 946usize,
        id: "aca96fa6c1860ef6",
        pattern: "(?:[^\\\\]|^)(?:\\\\{2})*(\"|[$]\\{?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/slurp_support.rb",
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
        index: 945usize,
        id: "34169e4d8cccf57c",
        pattern: "(?:[^\\\\]|^)(?:\\\\{2})*'",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/slurp_support.rb",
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
        index: 929usize,
        id: "ef1a176b120d9cf6",
        pattern: "(?:[ \\t]*(?:\\#.*)?(?:\\z|[\\r\\n]))+",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/config/basic_parser.rb",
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
        index: 928usize,
        id: "43115f30adb47f80",
        pattern: "(?:[ \\t\\r\\n]|\\z|\\#.*?(?:\\z|[\\r\\n]))+",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/config/basic_parser.rb",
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
        index: 927usize,
        id: "43116030adb48133",
        pattern: "(?:[ \\t\\r\\n]|\\z|\\#.*?(?:\\z|[\\r\\n]))*",
        engine: "Ruby Onigmo",
        url: "https://github.com/fluent/fluentd/blob/ed864f0e8dfae73a276d7f563cc3bb22f0a39df7/lib/fluent/config/basic_parser.rb",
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
        index: 10591usize,
        id: "74b687b26113426d",
        pattern: "^<\\s*(/\\s*)?([a-zA-Z0-9\\-]+)\\s*([^>]*)>?|(<!--.*?-->)$",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Utility/Xss.php",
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
        index: 10583usize,
        id: "4b7898b7821a0dda",
        pattern: "^<\\?(?:php)?|\\?>\\s*+$",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/src/Runner/Phpt/TestCase.php",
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
];
mod measurements {
    use super::*;
    fn setup_native_d330c10189573e5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D330C10189573E5F,
        GROUP_NAME,
        "count_pcre_toolbar_subtrees_d330c10189573e5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d330c10189573e5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d330c10189573e5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d330c10189573e5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d330c10189573e5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d330c10189573e5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d330c10189573e5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d330c10189573e5f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d330c10189573e5f)]
    #[bench::space_run(args = (8usize), setup = setup_native_d330c10189573e5f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d330c10189573e5f)]
    #[bench::alternating(args = (10usize), setup = setup_native_d330c10189573e5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d330c10189573e5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d330c10189573e5f)]
    fn native_d330c10189573e5f(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d330c10189573e5f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d330c10189573e5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D330C10189573E5F,
        GROUP_NAME,
        "count_rust_toolbar_subtrees_d330c10189573e5f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d330c10189573e5f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d330c10189573e5f)]
    fn rust_d330c10189573e5f(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d330c10189573e5f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d330c10189573e5f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D330C10189573E5F,
        GROUP_NAME,
        "count_rust_toolbar_subtrees_d330c10189573e5f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d330c10189573e5f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d330c10189573e5f)]
    fn reference_d330c10189573e5f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d330c10189573e5f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99243132b0fb0dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99243132B0FB0DCD,
        GROUP_NAME,
        "count_pcre_github_com_zip_tar_99243132b0fb0dcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::space_run(args = (8usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::alternating(args = (10usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99243132b0fb0dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99243132b0fb0dcd)]
    fn native_99243132b0fb0dcd(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99243132b0fb0dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99243132b0fb0dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99243132B0FB0DCD,
        GROUP_NAME,
        "count_rust_github_com_zip_tar_99243132b0fb0dcd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99243132b0fb0dcd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99243132b0fb0dcd)]
    fn rust_99243132b0fb0dcd(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99243132b0fb0dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99243132b0fb0dcd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99243132B0FB0DCD,
        GROUP_NAME,
        "count_rust_github_com_zip_tar_99243132b0fb0dcd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99243132b0fb0dcd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99243132b0fb0dcd)]
    fn reference_99243132b0fb0dcd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99243132b0fb0dcd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87d98770121ca9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87D98770121CA9B0,
        GROUP_NAME,
        "count_pcre_d_tar_gz_87d98770121ca9b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87d98770121ca9b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87d98770121ca9b0)]
    fn native_87d98770121ca9b0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87d98770121ca9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_87d98770121ca9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_87D98770121CA9B0,
        GROUP_NAME,
        "count_rust_d_tar_gz_87d98770121ca9b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_87d98770121ca9b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_87d98770121ca9b0)]
    fn rust_87d98770121ca9b0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_87d98770121ca9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_87d98770121ca9b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_87D98770121CA9B0,
        GROUP_NAME,
        "count_rust_d_tar_gz_87d98770121ca9b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_87d98770121ca9b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_87d98770121ca9b0)]
    fn reference_87d98770121ca9b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_87d98770121ca9b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9af3d62a02f4cf47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9AF3D62A02F4CF47,
        GROUP_NAME,
        "count_pcre_resources_config_services_xm_9af3d62a02f4cf47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::space_run(args = (8usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::alternating(args = (10usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9af3d62a02f4cf47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9af3d62a02f4cf47)]
    fn native_9af3d62a02f4cf47(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9af3d62a02f4cf47"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9af3d62a02f4cf47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9AF3D62A02F4CF47,
        GROUP_NAME,
        "count_rust_resources_config_services_xm_9af3d62a02f4cf47"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9af3d62a02f4cf47)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9af3d62a02f4cf47)]
    fn rust_9af3d62a02f4cf47(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9af3d62a02f4cf47"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9af3d62a02f4cf47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9AF3D62A02F4CF47,
        GROUP_NAME,
        "count_rust_resources_config_services_xm_9af3d62a02f4cf47"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9af3d62a02f4cf47)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9af3d62a02f4cf47)]
    fn reference_9af3d62a02f4cf47(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9af3d62a02f4cf47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f7cce6e785095d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7CCE6E785095D74,
        GROUP_NAME,
        "count_pcre_resources_config_services_ph_f7cce6e785095d74"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7cce6e785095d74)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7cce6e785095d74)]
    fn native_f7cce6e785095d74(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7cce6e785095d74"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7cce6e785095d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7CCE6E785095D74,
        GROUP_NAME,
        "count_rust_resources_config_services_ph_f7cce6e785095d74"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7cce6e785095d74)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7cce6e785095d74)]
    fn rust_f7cce6e785095d74(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7cce6e785095d74"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7cce6e785095d74(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7CCE6E785095D74,
        GROUP_NAME,
        "count_rust_resources_config_services_ph_f7cce6e785095d74"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7cce6e785095d74)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7cce6e785095d74)]
    fn reference_f7cce6e785095d74(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7cce6e785095d74"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94495ac5019443e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94495AC5019443E2,
        GROUP_NAME,
        "count_pcre_https_www_share_descript_94495ac5019443e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94495ac5019443e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94495ac5019443e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94495ac5019443e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94495ac5019443e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94495ac5019443e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94495ac5019443e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94495ac5019443e2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94495ac5019443e2)]
    #[bench::space_run(args = (8usize), setup = setup_native_94495ac5019443e2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94495ac5019443e2)]
    #[bench::alternating(args = (10usize), setup = setup_native_94495ac5019443e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94495ac5019443e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94495ac5019443e2)]
    fn native_94495ac5019443e2(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94495ac5019443e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94495ac5019443e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94495AC5019443E2,
        GROUP_NAME,
        "count_rust_https_www_share_descript_94495ac5019443e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94495ac5019443e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94495ac5019443e2)]
    fn rust_94495ac5019443e2(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94495ac5019443e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94495ac5019443e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94495AC5019443E2,
        GROUP_NAME,
        "count_rust_https_www_share_descript_94495ac5019443e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94495ac5019443e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94495ac5019443e2)]
    fn reference_94495ac5019443e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94495ac5019443e2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ca70e8f9188f40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6CA70E8F9188F40A,
        GROUP_NAME,
        "count_pcre_https_www_loom_com_6ca70e8f9188f40a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ca70e8f9188f40a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ca70e8f9188f40a)]
    fn native_6ca70e8f9188f40a(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ca70e8f9188f40a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ca70e8f9188f40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CA70E8F9188F40A,
        GROUP_NAME,
        "count_rust_https_www_loom_com_6ca70e8f9188f40a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ca70e8f9188f40a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ca70e8f9188f40a)]
    fn rust_6ca70e8f9188f40a(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ca70e8f9188f40a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ca70e8f9188f40a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CA70E8F9188F40A,
        GROUP_NAME,
        "count_rust_https_www_loom_com_6ca70e8f9188f40a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ca70e8f9188f40a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ca70e8f9188f40a)]
    fn reference_6ca70e8f9188f40a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ca70e8f9188f40a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_41e72bd54ed20c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_41E72BD54ED20C29,
        GROUP_NAME,
        "count_pcre_sharing_group_id_0_41e72bd54ed20c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::space_run(args = (8usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::alternating(args = (10usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_41e72bd54ed20c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_41e72bd54ed20c29)]
    fn native_41e72bd54ed20c29(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_41e72bd54ed20c29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_41e72bd54ed20c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_41E72BD54ED20C29,
        GROUP_NAME,
        "count_rust_sharing_group_id_0_41e72bd54ed20c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_41e72bd54ed20c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_41e72bd54ed20c29)]
    fn rust_41e72bd54ed20c29(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_41e72bd54ed20c29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_41e72bd54ed20c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_41E72BD54ED20C29,
        GROUP_NAME,
        "count_rust_sharing_group_id_0_41e72bd54ed20c29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_41e72bd54ed20c29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_41e72bd54ed20c29)]
    fn reference_41e72bd54ed20c29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_41e72bd54ed20c29"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59dae4bfbe50eb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59DAE4BFBE50EB71,
        GROUP_NAME,
        "count_pcre_event_id_0_9_59dae4bfbe50eb71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::space_run(args = (8usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::alternating(args = (10usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59dae4bfbe50eb71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59dae4bfbe50eb71)]
    fn native_59dae4bfbe50eb71(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59dae4bfbe50eb71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59dae4bfbe50eb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59DAE4BFBE50EB71,
        GROUP_NAME,
        "count_rust_event_id_0_9_59dae4bfbe50eb71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59dae4bfbe50eb71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59dae4bfbe50eb71)]
    fn rust_59dae4bfbe50eb71(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59dae4bfbe50eb71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59dae4bfbe50eb71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59DAE4BFBE50EB71,
        GROUP_NAME,
        "count_rust_event_id_0_9_59dae4bfbe50eb71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59dae4bfbe50eb71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59dae4bfbe50eb71)]
    fn reference_59dae4bfbe50eb71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59dae4bfbe50eb71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7df9c76b2943813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7DF9C76B2943813,
        GROUP_NAME,
        "count_pcre_distribution_0_9_a7df9c76b2943813"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7df9c76b2943813)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7df9c76b2943813)]
    fn native_a7df9c76b2943813(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7df9c76b2943813"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a7df9c76b2943813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A7DF9C76B2943813,
        GROUP_NAME,
        "count_rust_distribution_0_9_a7df9c76b2943813"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a7df9c76b2943813)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a7df9c76b2943813)]
    fn rust_a7df9c76b2943813(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a7df9c76b2943813"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a7df9c76b2943813(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A7DF9C76B2943813,
        GROUP_NAME,
        "count_rust_distribution_0_9_a7df9c76b2943813"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a7df9c76b2943813)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a7df9c76b2943813)]
    fn reference_a7df9c76b2943813(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a7df9c76b2943813"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c8f453c1e428477b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C8F453C1E428477B,
        GROUP_NAME,
        "count_pcre_uuid_0_9a_f_c8f453c1e428477b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c8f453c1e428477b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c8f453c1e428477b)]
    fn native_c8f453c1e428477b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c8f453c1e428477b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c8f453c1e428477b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C8F453C1E428477B,
        GROUP_NAME,
        "count_rust_uuid_0_9a_f_c8f453c1e428477b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c8f453c1e428477b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c8f453c1e428477b)]
    fn rust_c8f453c1e428477b(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c8f453c1e428477b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c8f453c1e428477b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C8F453C1E428477B,
        GROUP_NAME,
        "count_rust_uuid_0_9a_f_c8f453c1e428477b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c8f453c1e428477b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c8f453c1e428477b)]
    fn reference_c8f453c1e428477b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c8f453c1e428477b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dcdc7e047331460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3DCDC7E047331460, GROUP_NAME, "count_pcre_2_z_3dcdc7e047331460")]
    #[bench::empty(args = (0usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dcdc7e047331460)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dcdc7e047331460)]
    fn native_3dcdc7e047331460(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dcdc7e047331460"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3dcdc7e047331460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3DCDC7E047331460, GROUP_NAME, "count_rust_2_z_3dcdc7e047331460")]
    #[bench::empty(args = (0usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3dcdc7e047331460)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3dcdc7e047331460)]
    fn rust_3dcdc7e047331460(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3dcdc7e047331460"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3dcdc7e047331460(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3DCDC7E047331460,
        GROUP_NAME,
        "count_rust_2_z_3dcdc7e047331460"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3dcdc7e047331460)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3dcdc7e047331460)]
    fn reference_3dcdc7e047331460(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3dcdc7e047331460"
        );
        std::hint::black_box(result)
    }
    fn setup_native_aca96fa6c1860ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_ACA96FA6C1860EF6, GROUP_NAME, "count_pcre_2_aca96fa6c1860ef6")]
    #[bench::empty(args = (0usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::space_run(args = (8usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::alternating(args = (10usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_aca96fa6c1860ef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_aca96fa6c1860ef6)]
    fn native_aca96fa6c1860ef6(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_aca96fa6c1860ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_aca96fa6c1860ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_ACA96FA6C1860EF6, GROUP_NAME, "count_rust_2_aca96fa6c1860ef6")]
    #[bench::empty(args = (0usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_aca96fa6c1860ef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_aca96fa6c1860ef6)]
    fn rust_aca96fa6c1860ef6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_aca96fa6c1860ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_aca96fa6c1860ef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACA96FA6C1860EF6,
        GROUP_NAME,
        "count_rust_2_aca96fa6c1860ef6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_aca96fa6c1860ef6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_aca96fa6c1860ef6)]
    fn reference_aca96fa6c1860ef6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_aca96fa6c1860ef6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34169e4d8cccf57c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_34169E4D8CCCF57C, GROUP_NAME, "count_rust_2_34169e4d8cccf57c")]
    #[bench::empty(args = (0usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34169e4d8cccf57c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34169e4d8cccf57c)]
    fn rust_34169e4d8cccf57c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34169e4d8cccf57c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34169e4d8cccf57c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34169E4D8CCCF57C,
        GROUP_NAME,
        "count_rust_2_34169e4d8cccf57c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34169e4d8cccf57c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34169e4d8cccf57c)]
    fn reference_34169e4d8cccf57c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34169e4d8cccf57c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef1a176b120d9cf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF1A176B120D9CF6,
        GROUP_NAME,
        "count_rust_t_z_r_n_ef1a176b120d9cf6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef1a176b120d9cf6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef1a176b120d9cf6)]
    fn rust_ef1a176b120d9cf6(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef1a176b120d9cf6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef1a176b120d9cf6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF1A176B120D9CF6,
        GROUP_NAME,
        "count_rust_t_z_r_n_ef1a176b120d9cf6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef1a176b120d9cf6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef1a176b120d9cf6)]
    fn reference_ef1a176b120d9cf6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef1a176b120d9cf6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43115f30adb47f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43115F30ADB47F80,
        GROUP_NAME,
        "count_rust_t_r_n_z_43115f30adb47f80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43115f30adb47f80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43115f30adb47f80)]
    fn rust_43115f30adb47f80(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43115f30adb47f80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43115f30adb47f80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43115F30ADB47F80,
        GROUP_NAME,
        "count_rust_t_r_n_z_43115f30adb47f80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43115f30adb47f80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43115f30adb47f80)]
    fn reference_43115f30adb47f80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43115f30adb47f80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_43116030adb48133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_43116030ADB48133,
        GROUP_NAME,
        "count_rust_t_r_n_z_43116030adb48133"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_43116030adb48133)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_43116030adb48133)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_43116030adb48133)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_43116030adb48133)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_43116030adb48133)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_43116030adb48133)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_43116030adb48133)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_43116030adb48133)]
    #[bench::space_run(args = (8usize), setup = setup_rust_43116030adb48133)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_43116030adb48133)]
    #[bench::alternating(args = (10usize), setup = setup_rust_43116030adb48133)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_43116030adb48133)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_43116030adb48133)]
    fn rust_43116030adb48133(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_43116030adb48133"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_43116030adb48133(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_43116030ADB48133,
        GROUP_NAME,
        "count_rust_t_r_n_z_43116030adb48133"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_43116030adb48133)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_43116030adb48133)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_43116030adb48133)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_43116030adb48133)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_43116030adb48133)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_43116030adb48133)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_43116030adb48133)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_43116030adb48133)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_43116030adb48133)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_43116030adb48133)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_43116030adb48133)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_43116030adb48133)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_43116030adb48133)]
    fn reference_43116030adb48133(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_43116030adb48133"
        );
        std::hint::black_box(result)
    }
    fn setup_native_74b687b26113426d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_74B687B26113426D,
        GROUP_NAME,
        "count_pcre_s_s_a_za_74b687b26113426d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_74b687b26113426d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_74b687b26113426d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_74b687b26113426d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_74b687b26113426d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_74b687b26113426d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_74b687b26113426d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_74b687b26113426d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_74b687b26113426d)]
    #[bench::space_run(args = (8usize), setup = setup_native_74b687b26113426d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_74b687b26113426d)]
    #[bench::alternating(args = (10usize), setup = setup_native_74b687b26113426d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_74b687b26113426d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_74b687b26113426d)]
    fn native_74b687b26113426d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_74b687b26113426d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_74b687b26113426d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_74B687B26113426D,
        GROUP_NAME,
        "count_rust_s_s_a_za_74b687b26113426d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_74b687b26113426d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_74b687b26113426d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_74b687b26113426d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_74b687b26113426d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_74b687b26113426d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_74b687b26113426d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_74b687b26113426d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_74b687b26113426d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_74b687b26113426d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_74b687b26113426d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_74b687b26113426d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_74b687b26113426d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_74b687b26113426d)]
    fn rust_74b687b26113426d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_74b687b26113426d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_74b687b26113426d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_74B687B26113426D,
        GROUP_NAME,
        "count_rust_s_s_a_za_74b687b26113426d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_74b687b26113426d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_74b687b26113426d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_74b687b26113426d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_74b687b26113426d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_74b687b26113426d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_74b687b26113426d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_74b687b26113426d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_74b687b26113426d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_74b687b26113426d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_74b687b26113426d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_74b687b26113426d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_74b687b26113426d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_74b687b26113426d)]
    fn reference_74b687b26113426d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_74b687b26113426d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4b7898b7821a0dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4B7898B7821A0DDA,
        GROUP_NAME,
        "count_pcre_php_s_4b7898b7821a0dda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::space_run(args = (8usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::alternating(args = (10usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4b7898b7821a0dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4b7898b7821a0dda)]
    fn native_4b7898b7821a0dda(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4b7898b7821a0dda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b7898b7821a0dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_4B7898B7821A0DDA, GROUP_NAME, "count_rust_php_s_4b7898b7821a0dda")]
    #[bench::empty(args = (0usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b7898b7821a0dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b7898b7821a0dda)]
    fn rust_4b7898b7821a0dda(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b7898b7821a0dda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b7898b7821a0dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B7898B7821A0DDA,
        GROUP_NAME,
        "count_rust_php_s_4b7898b7821a0dda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b7898b7821a0dda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b7898b7821a0dda)]
    fn reference_4b7898b7821a0dda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b7898b7821a0dda"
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
                criterion::BenchmarkId::new(NATIVE_D330C10189573E5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d330c10189573e5f(regime);
                    bencher.iter(|| native_d330c10189573e5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D330C10189573E5F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d330c10189573e5f(regime);
                    bencher.iter(|| rust_d330c10189573e5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D330C10189573E5F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d330c10189573e5f(regime);
                    bencher.iter(|| reference_d330c10189573e5f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99243132B0FB0DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99243132b0fb0dcd(regime);
                    bencher.iter(|| native_99243132b0fb0dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99243132B0FB0DCD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99243132b0fb0dcd(regime);
                    bencher.iter(|| rust_99243132b0fb0dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99243132B0FB0DCD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99243132b0fb0dcd(regime);
                    bencher.iter(|| reference_99243132b0fb0dcd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87D98770121CA9B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87d98770121ca9b0(regime);
                    bencher.iter(|| native_87d98770121ca9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_87D98770121CA9B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_87d98770121ca9b0(regime);
                    bencher.iter(|| rust_87d98770121ca9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_87D98770121CA9B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_87d98770121ca9b0(regime);
                    bencher.iter(|| reference_87d98770121ca9b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9AF3D62A02F4CF47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9af3d62a02f4cf47(regime);
                    bencher.iter(|| native_9af3d62a02f4cf47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9AF3D62A02F4CF47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9af3d62a02f4cf47(regime);
                    bencher.iter(|| rust_9af3d62a02f4cf47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9AF3D62A02F4CF47.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9af3d62a02f4cf47(regime);
                    bencher.iter(|| reference_9af3d62a02f4cf47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F7CCE6E785095D74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7cce6e785095d74(regime);
                    bencher.iter(|| native_f7cce6e785095d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7CCE6E785095D74.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7cce6e785095d74(regime);
                    bencher.iter(|| rust_f7cce6e785095d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7CCE6E785095D74.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7cce6e785095d74(regime);
                    bencher.iter(|| reference_f7cce6e785095d74(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94495AC5019443E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94495ac5019443e2(regime);
                    bencher.iter(|| native_94495ac5019443e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94495AC5019443E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94495ac5019443e2(regime);
                    bencher.iter(|| rust_94495ac5019443e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94495AC5019443E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94495ac5019443e2(regime);
                    bencher.iter(|| reference_94495ac5019443e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6CA70E8F9188F40A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ca70e8f9188f40a(regime);
                    bencher.iter(|| native_6ca70e8f9188f40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CA70E8F9188F40A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ca70e8f9188f40a(regime);
                    bencher.iter(|| rust_6ca70e8f9188f40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CA70E8F9188F40A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ca70e8f9188f40a(regime);
                    bencher.iter(|| reference_6ca70e8f9188f40a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_41E72BD54ED20C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_41e72bd54ed20c29(regime);
                    bencher.iter(|| native_41e72bd54ed20c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_41E72BD54ED20C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_41e72bd54ed20c29(regime);
                    bencher.iter(|| rust_41e72bd54ed20c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_41E72BD54ED20C29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_41e72bd54ed20c29(regime);
                    bencher.iter(|| reference_41e72bd54ed20c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59DAE4BFBE50EB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59dae4bfbe50eb71(regime);
                    bencher.iter(|| native_59dae4bfbe50eb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59DAE4BFBE50EB71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59dae4bfbe50eb71(regime);
                    bencher.iter(|| rust_59dae4bfbe50eb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59DAE4BFBE50EB71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59dae4bfbe50eb71(regime);
                    bencher.iter(|| reference_59dae4bfbe50eb71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7DF9C76B2943813.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7df9c76b2943813(regime);
                    bencher.iter(|| native_a7df9c76b2943813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A7DF9C76B2943813.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a7df9c76b2943813(regime);
                    bencher.iter(|| rust_a7df9c76b2943813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A7DF9C76B2943813.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a7df9c76b2943813(regime);
                    bencher.iter(|| reference_a7df9c76b2943813(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C8F453C1E428477B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c8f453c1e428477b(regime);
                    bencher.iter(|| native_c8f453c1e428477b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C8F453C1E428477B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c8f453c1e428477b(regime);
                    bencher.iter(|| rust_c8f453c1e428477b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C8F453C1E428477B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c8f453c1e428477b(regime);
                    bencher.iter(|| reference_c8f453c1e428477b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DCDC7E047331460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dcdc7e047331460(regime);
                    bencher.iter(|| native_3dcdc7e047331460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3DCDC7E047331460.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3dcdc7e047331460(regime);
                    bencher.iter(|| rust_3dcdc7e047331460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3DCDC7E047331460.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3dcdc7e047331460(regime);
                    bencher.iter(|| reference_3dcdc7e047331460(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ACA96FA6C1860EF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_aca96fa6c1860ef6(regime);
                    bencher.iter(|| native_aca96fa6c1860ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACA96FA6C1860EF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_aca96fa6c1860ef6(regime);
                    bencher.iter(|| rust_aca96fa6c1860ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACA96FA6C1860EF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_aca96fa6c1860ef6(regime);
                    bencher.iter(|| reference_aca96fa6c1860ef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34169E4D8CCCF57C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34169e4d8cccf57c(regime);
                    bencher.iter(|| rust_34169e4d8cccf57c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34169E4D8CCCF57C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34169e4d8cccf57c(regime);
                    bencher.iter(|| reference_34169e4d8cccf57c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF1A176B120D9CF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef1a176b120d9cf6(regime);
                    bencher.iter(|| rust_ef1a176b120d9cf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF1A176B120D9CF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef1a176b120d9cf6(regime);
                    bencher.iter(|| reference_ef1a176b120d9cf6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43115F30ADB47F80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43115f30adb47f80(regime);
                    bencher.iter(|| rust_43115f30adb47f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43115F30ADB47F80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43115f30adb47f80(regime);
                    bencher.iter(|| reference_43115f30adb47f80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_43116030ADB48133.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_43116030adb48133(regime);
                    bencher.iter(|| rust_43116030adb48133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_43116030ADB48133.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_43116030adb48133(regime);
                    bencher.iter(|| reference_43116030adb48133(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_74B687B26113426D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_74b687b26113426d(regime);
                    bencher.iter(|| native_74b687b26113426d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_74B687B26113426D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_74b687b26113426d(regime);
                    bencher.iter(|| rust_74b687b26113426d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_74B687B26113426D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_74b687b26113426d(regime);
                    bencher.iter(|| reference_74b687b26113426d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4B7898B7821A0DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4b7898b7821a0dda(regime);
                    bencher.iter(|| native_4b7898b7821a0dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B7898B7821A0DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b7898b7821a0dda(regime);
                    bencher.iter(|| rust_4b7898b7821a0dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B7898B7821A0DDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b7898b7821a0dda(regime);
                    bencher.iter(|| reference_4b7898b7821a0dda(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D330C10189573E5F , RUST_D330C10189573E5F , REFERENCE_D330C10189573E5F , NATIVE_99243132B0FB0DCD , RUST_99243132B0FB0DCD , REFERENCE_99243132B0FB0DCD , NATIVE_87D98770121CA9B0 , RUST_87D98770121CA9B0 , REFERENCE_87D98770121CA9B0 , NATIVE_9AF3D62A02F4CF47 , RUST_9AF3D62A02F4CF47 , REFERENCE_9AF3D62A02F4CF47 , NATIVE_F7CCE6E785095D74 , RUST_F7CCE6E785095D74 , REFERENCE_F7CCE6E785095D74 , NATIVE_94495AC5019443E2 , RUST_94495AC5019443E2 , REFERENCE_94495AC5019443E2 , NATIVE_6CA70E8F9188F40A , RUST_6CA70E8F9188F40A , REFERENCE_6CA70E8F9188F40A , NATIVE_41E72BD54ED20C29 , RUST_41E72BD54ED20C29 , REFERENCE_41E72BD54ED20C29 , NATIVE_59DAE4BFBE50EB71 , RUST_59DAE4BFBE50EB71 , REFERENCE_59DAE4BFBE50EB71 , NATIVE_A7DF9C76B2943813 , RUST_A7DF9C76B2943813 , REFERENCE_A7DF9C76B2943813 , NATIVE_C8F453C1E428477B , RUST_C8F453C1E428477B , REFERENCE_C8F453C1E428477B , NATIVE_3DCDC7E047331460 , RUST_3DCDC7E047331460 , REFERENCE_3DCDC7E047331460 , NATIVE_ACA96FA6C1860EF6 , RUST_ACA96FA6C1860EF6 , REFERENCE_ACA96FA6C1860EF6 , RUST_34169E4D8CCCF57C , REFERENCE_34169E4D8CCCF57C , RUST_EF1A176B120D9CF6 , REFERENCE_EF1A176B120D9CF6 , RUST_43115F30ADB47F80 , REFERENCE_43115F30ADB47F80 , RUST_43116030ADB48133 , REFERENCE_43116030ADB48133 , NATIVE_74B687B26113426D , RUST_74B687B26113426D , REFERENCE_74B687B26113426D , NATIVE_4B7898B7821A0DDA , RUST_4B7898B7821A0DDA , REFERENCE_4B7898B7821A0DDA] , } , } ,);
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
