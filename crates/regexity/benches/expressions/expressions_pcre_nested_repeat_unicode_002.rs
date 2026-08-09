//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_nested_repeat_unicode_002";
regexity::regex!(Native0, "(?:\\*\\*\\*\\s*)?ERROR:\\s+(.+)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?:\\*\\*\\*\\s*)?ERROR:\\s+(.+)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "(?:https?://)?(?:player\\.|www\\.)?vimeo\\.com/(?:video/|embed/|watch)?(?:ondemand/\\w+/)?(?<video_id>\\d*)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "(?:https?://)?(?:player\\.|www\\.)?vimeo\\.com/(?:video/|embed/|watch)?(?:ondemand/\\w+/)?(?<video_id>\\d*)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "(?:(?:tcp|tls)://)?([^:?]+)(?:\\:(\\d+))?(?<options>\\?.+)?",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "(?:(?:tcp|tls)://)?([^:?]+)(?:\\:(\\d+))?(?<options>\\?.+)?",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "v?(\\d+(?:\\.\\d+)+)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "v?(\\d+(?:\\.\\d+)+)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    ",?([^,:]+)\\:(\\d{1,5})(?:\\:(\\d+))?",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    ",?([^,:]+)\\:(\\d{1,5})(?:\\:(\\d+))?",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "-?(?:\\d+(?:\\.\\d+)?|\\.\\d+)rad", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "-?(?:\\d+(?:\\.\\d+)?|\\.\\d+)rad", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "(?:repeating-)?(?:linear|radial|conic)-gradient\\((?:[^()]|\\([^()]*\\))*\\)",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "(?:repeating-)?(?:linear|radial|conic)-gradient\\((?:[^()]|\\([^()]*\\))*\\)",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "[^,\\s\"](?:[^,\"]|\"[^\"]*\")*", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "[^,\\s\"](?:[^,\"]|\"[^\"]*\")*", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "\\so(deprecated|disabled)\\s+\"((?:\\\\\"|[^\"])*)\"(?:\\s*,\\s*\"((?:\\\\\"|[^\"])*))?\"",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "\\so(deprecated|disabled)\\s+\"((?:\\\\\"|[^\"])*)\"(?:\\s*,\\s*\"((?:\\\\\"|[^\"])*))?\"",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "(?:\\sand|\\sreceived\\safter)\\s(\\d+(?:\\.\\d+)?)\\sms\\s",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "(?:\\sand|\\sreceived\\safter)\\s(\\d+(?:\\.\\d+)?)\\sms\\s",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "\\{\\{settings:([a-z][a-z0-9_]*(?:,[a-z][a-z0-9_]*)*)(?:\\|([^{}|]+))?\\}\\}",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "\\{\\{settings:([a-z][a-z0-9_]*(?:,[a-z][a-z0-9_]*)*)(?:\\|([^{}|]+))?\\}\\}",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "5\\.5\\.5-(\\d+(?:\\.\\d+){0,2})-MariaDB",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "5\\.5\\.5-(\\d+(?:\\.\\d+){0,2})-MariaDB",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\'([^\\']*(?:\\'\\'[^\\']*)*)\\'",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\'([^\\']*(?:\\'\\'[^\\']*)*)\\'", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\\"([^\\\\\"]*(?:\\\\.[^\\\\\"]*)*)\\\"",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\\"([^\\\\\"]*(?:\\\\.[^\\\\\"]*)*)\\\"",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "=\"(october:\\/\\/[^\"#]+)(#[^\"]+)?\"",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "=\"(october:\\/\\/[^\"#]+)(#[^\"]+)?\"",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\[([^<>&/\\[\\]\\x00-\\x20=]++)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\[([^<>&/\\[\\]\\x00-\\x20=]++)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "\\{([^{}]*+)\\}", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "\\{([^{}]*+)\\}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "@\\(([^:/\\r\\n)]+)(?::[[:blank:]]*([a-z][a-zA-Z0-9_+]+)[[:blank:]]*)?(?:/((?:\\w|[$])*)[[:blank:]]*)?\\)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "@\\(([^:/\\r\\n)]+)(?::[[:blank:]]*([a-z][a-zA-Z0-9_+]+)[[:blank:]]*)?(?:/((?:\\w|[$])*)[[:blank:]]*)?\\)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "https://pl\\.kotl\\.in/(?<id>[\\w-]+)(?:\\?)?(?<params>[\\w=&]+)?",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "https://pl\\.kotl\\.in/(?<id>[\\w-]+)(?:\\?)?(?<params>[\\w=&]+)?",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "<([\\w._-]+):?([^>]+)?>", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "<([\\w._-]+):?([^>]+)?>", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "@(?<lon>[\\d.-]+),(?<lat>[\\d.-]+),(?<zoom>\\d+)(\\.\\d+)?(?<mz>[mz])",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "@(?<lon>[\\d.-]+),(?<lat>[\\d.-]+),(?<zoom>\\d+)(\\.\\d+)?(?<mz>[mz])",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "github\\.com/(?<org>[^/]+)/(?<repo>[^/]+)/blob/(?<sha1>[^/]+)/(?<file>[^#]+)(#(L(?<from>[^-]*)(-L(?<to>.*))?))?",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "github\\.com/(?<org>[^/]+)/(?<repo>[^/]+)/blob/(?<sha1>[^/]+)/(?<file>[^#]+)(#(L(?<from>[^-]*)(-L(?<to>.*))?))?",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "gitlab\\.com/(?<user>[^/]+)/(?<repo>[^/]+)/blob/(?<sha1>[^/]+)/(?<file>[^#]+)(#(L(?<from>[^-]*)(-L(?<to>.*))?))?",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "gitlab\\.com/(?<user>[^/]+)/(?<repo>[^/]+)/blob/(?<sha1>[^/]+)/(?<file>[^#]+)(#(L(?<from>[^-]*)(-L(?<to>.*))?))?",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "https://(?<subdomain>[\\w-]+)\\.netlify\\.app(?<path>/\\S*)?",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "https://(?<subdomain>[\\w-]+)\\.netlify\\.app(?<path>/\\S*)?",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    ">([^ ]*)\\s*(.*)\\s*(?:md5:(.*))?",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, ">([^ ]*)\\s*(.*)\\s*(?:md5:(.*))?", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "<(.*)>[; ]?[; ]?(.*)?", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "<(.*)>[; ]?[; ]?(.*)?", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "https://stackoverflow\\.com/(q|a|questions)/\\d{1,20}(?:/[\\w-]+)?",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "https://stackoverflow\\.com/(q|a|questions)/\\d{1,20}(?:/[\\w-]+)?",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "%(?:\\s*[0-9a-f]){2,}", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "%(?:\\s*[0-9a-f]){2,}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "<[a-zA-Z0-9]+(?: [^<>]+>)*", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "<[a-zA-Z0-9]+(?: [^<>]+>)*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(
    Native29,
    "https://github\\.com/phpstan/phpstan-src/commit/[a-f0-9]+(?:\\s+.*)?",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Rust29,
    "https://github\\.com/phpstan/phpstan-src/commit/[a-f0-9]+(?:\\s+.*)?",
    dialect = Rust
);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "config_name\\s++[\"'](\\w+)['\"]", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "config_name\\s++[\"'](\\w+)['\"]", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "ack\\s+(?<version>\\d+[.]\\d+(_\\d+)?)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "ack\\s+(?<version>\\d+[.]\\d+(_\\d+)?)",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 960usize,
        id: "17798aadcefe697b",
        pattern: "(?:\\*\\*\\*\\s*)?ERROR:\\s+(.+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane_core/lib/fastlane_core/itunes_transporter.rb",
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
        index: 1098usize,
        id: "9328d7ee53b277d9",
        pattern: "(?:https?://)?(?:player\\.|www\\.)?vimeo\\.com/(?:video/|embed/|watch)?(?:ondemand/\\w+/)?(?<video_id>\\d*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/vimeo_tag.rb",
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
        index: 856usize,
        id: "b3d92cf8f4eb9d53",
        pattern: "(?:(?:tcp|tls)://)?([^:?]+)(?:\\:(\\d+))?(?<options>\\?.+)?",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Session/drivers/Session_redis_driver.php",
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
        index: 13871usize,
        id: "7aea57888f86a602",
        pattern: "v?(\\d+(?:\\.\\d+)+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/github_releases.rb",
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
        index: 3274usize,
        id: "f688bd062f4121ec",
        pattern: ",?([^,:]+)\\:(\\d{1,5})(?:\\:(\\d+))?",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Session/drivers/Session_memcached_driver.php",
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
        index: 3349usize,
        id: "04049b31c448629a",
        pattern: "-?(?:\\d+(?:\\.\\d+)?|\\.\\d+)rad",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/banzai/color_parser.rb",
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
        index: 1111usize,
        id: "fb7cb46881806cfd",
        pattern: "(?:repeating-)?(?:linear|radial|conic)-gradient\\((?:[^()]|\\([^()]*\\))*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 5864usize,
        id: "5b76dc095ff2ec64",
        pattern: "[^,\\s\"](?:[^,\"]|\"[^\"]*\")*",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/http/mime_type.rb",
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
        index: 8359usize,
        id: "eed61c968006a80e",
        pattern: "\\so(deprecated|disabled)\\s+\"((?:\\\\\"|[^\"])*)\"(?:\\s*,\\s*\"((?:\\\\\"|[^\"])*))?\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/yard/docstring_parser.rb",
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
        index: 1012usize,
        id: "8f17c77d5db59195",
        pattern: "(?:\\sand|\\sreceived\\safter)\\s(\\d+(?:\\.\\d+)?)\\sms\\s",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/SipSak.pm",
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
        index: 8531usize,
        id: "1034dc8a7e603c14",
        pattern: "\\{\\{settings:([a-z][a-z0-9_]*(?:,[a-z][a-z0-9_]*)*)(?:\\|([^{}|]+))?\\}\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/site_settings/label_formatter.rb",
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
        index: 3706usize,
        id: "f21a0b8d43487285",
        pattern: "5\\.5\\.5-(\\d+(?:\\.\\d+){0,2})-MariaDB",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Db/Schema.php",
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
        index: 6365usize,
        id: "b7bf4380e2b58a0e",
        pattern: "\\'([^\\']*(?:\\'\\'[^\\']*)*)\\'",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 6229usize,
        id: "8165cfdb1dba5b62",
        pattern: "\\\"([^\\\\\"]*(?:\\\\.[^\\\\\"]*)*)\\\"",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
        index: 4486usize,
        id: "e3acdacb5a9411d1",
        pattern: "=\"(october:\\/\\/[^\"#]+)(#[^\"]+)?\"",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/classes/PageManager.php",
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
        index: 7346usize,
        id: "a478544d7b61b3ae",
        pattern: "\\[([^<>&/\\[\\]\\x00-\\x20=]++)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/shortcodes.php",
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
        index: 8467usize,
        id: "fc32539c64f89a7d",
        pattern: "\\{([^{}]*+)\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Config/Resource/GlobResource.php",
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
        index: 4554usize,
        id: "c2fa6f569bbb248d",
        pattern: "@\\(([^:/\\r\\n)]+)(?::[[:blank:]]*([a-z][a-zA-Z0-9_+]+)[[:blank:]]*)?(?:/((?:\\w|[$])*)[[:blank:]]*)?\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/parser/heredoc_support.rb",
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
        index: 13403usize,
        id: "bf78e77994bfc43e",
        pattern: "https://pl\\.kotl\\.in/(?<id>[\\w-]+)(?:\\?)?(?<params>[\\w=&]+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/kotlin_tag.rb",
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
        index: 4251usize,
        id: "ef5c5ffb98c28fe2",
        pattern: "<([\\w._-]+):?([^>]+)?>",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/UrlRule.php",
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
        index: 4528usize,
        id: "5958984cc13d42ac",
        pattern: "@(?<lon>[\\d.-]+),(?<lat>[\\d.-]+),(?<zoom>\\d+)(\\.\\d+)?(?<mz>[mz])",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
        index: 13332usize,
        id: "60fe59413395b015",
        pattern: "github\\.com/(?<org>[^/]+)/(?<repo>[^/]+)/blob/(?<sha1>[^/]+)/(?<file>[^#]+)(#(L(?<from>[^-]*)(-L(?<to>.*))?))?",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/github_blob_onebox.rb",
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
        index: 13336usize,
        id: "ed38b8008cd00ff2",
        pattern: "gitlab\\.com/(?<user>[^/]+)/(?<repo>[^/]+)/blob/(?<sha1>[^/]+)/(?<file>[^#]+)(#(L(?<from>[^-]*)(-L(?<to>.*))?))?",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/gitlab_blob_onebox.rb",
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
        index: 13380usize,
        id: "890cbcfd6bb41091",
        pattern: "https://(?<subdomain>[\\w-]+)\\.netlify\\.app(?<path>/\\S*)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/netlify_tag.rb",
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
        index: 4508usize,
        id: "c5964c882c855015",
        pattern: ">([^ ]*)\\s*(.*)\\s*(?:md5:(.*))?",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/gmap_f9.pm",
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
        index: 4240usize,
        id: "fb8f07b1a6e6f4c6",
        pattern: "<(.*)>[; ]?[; ]?(.*)?",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Http/HeaderUtility.php",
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
        index: 13406usize,
        id: "09eb887e4b297065",
        pattern: "https://stackoverflow\\.com/(q|a|questions)/\\d{1,20}(?:/[\\w-]+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/stackexchange_tag.rb",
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
        index: 354usize,
        id: "485acd9f4a5a4be9",
        pattern: "%(?:\\s*[0-9a-f]){2,}",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
        index: 4313usize,
        id: "6d459f8e9e613183",
        pattern: "<[a-zA-Z0-9]+(?: [^<>]+>)*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/media.php",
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
        index: 13401usize,
        id: "93eebf082b6e19fc",
        pattern: "https://github\\.com/phpstan/phpstan-src/commit/[a-f0-9]+(?:\\s+.*)?",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Command/BisectCommand.php",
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
        index: 13162usize,
        id: "2b6887f4724ac441",
        pattern: "config_name\\s++[\"'](\\w+)['\"]",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 13048usize,
        id: "3acd7ea824a915a6",
        pattern: "ack\\s+(?<version>\\d+[.]\\d+(_\\d+)?)",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/dev/timings.pl",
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
    fn setup_native_17798aadcefe697b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17798AADCEFE697B,
        GROUP_NAME,
        "count_pcre_s_error_s_17798aadcefe697b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17798aadcefe697b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17798aadcefe697b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17798aadcefe697b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17798aadcefe697b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17798aadcefe697b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17798aadcefe697b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17798aadcefe697b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17798aadcefe697b)]
    #[bench::space_run(args = (8usize), setup = setup_native_17798aadcefe697b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17798aadcefe697b)]
    #[bench::alternating(args = (10usize), setup = setup_native_17798aadcefe697b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17798aadcefe697b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17798aadcefe697b)]
    fn native_17798aadcefe697b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17798aadcefe697b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17798aadcefe697b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17798AADCEFE697B,
        GROUP_NAME,
        "count_rust_s_error_s_17798aadcefe697b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17798aadcefe697b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17798aadcefe697b)]
    fn rust_17798aadcefe697b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17798aadcefe697b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17798aadcefe697b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17798AADCEFE697B,
        GROUP_NAME,
        "count_rust_s_error_s_17798aadcefe697b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17798aadcefe697b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17798aadcefe697b)]
    fn reference_17798aadcefe697b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17798aadcefe697b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9328d7ee53b277d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9328D7EE53B277D9,
        GROUP_NAME,
        "count_pcre_https_player_www_vimeo_9328d7ee53b277d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::space_run(args = (8usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::alternating(args = (10usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9328d7ee53b277d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9328d7ee53b277d9)]
    fn native_9328d7ee53b277d9(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9328d7ee53b277d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9328d7ee53b277d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9328D7EE53B277D9,
        GROUP_NAME,
        "count_rust_https_player_www_vimeo_9328d7ee53b277d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9328d7ee53b277d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9328d7ee53b277d9)]
    fn rust_9328d7ee53b277d9(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9328d7ee53b277d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9328d7ee53b277d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9328D7EE53B277D9,
        GROUP_NAME,
        "count_rust_https_player_www_vimeo_9328d7ee53b277d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9328d7ee53b277d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9328d7ee53b277d9)]
    fn reference_9328d7ee53b277d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9328d7ee53b277d9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b3d92cf8f4eb9d53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B3D92CF8F4EB9D53,
        GROUP_NAME,
        "count_pcre_tcp_tls_d_options_b3d92cf8f4eb9d53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::space_run(args = (8usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::alternating(args = (10usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b3d92cf8f4eb9d53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b3d92cf8f4eb9d53)]
    fn native_b3d92cf8f4eb9d53(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b3d92cf8f4eb9d53"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b3d92cf8f4eb9d53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B3D92CF8F4EB9D53,
        GROUP_NAME,
        "count_rust_tcp_tls_d_options_b3d92cf8f4eb9d53"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b3d92cf8f4eb9d53)]
    fn rust_b3d92cf8f4eb9d53(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b3d92cf8f4eb9d53"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b3d92cf8f4eb9d53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B3D92CF8F4EB9D53,
        GROUP_NAME,
        "count_rust_tcp_tls_d_options_b3d92cf8f4eb9d53"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b3d92cf8f4eb9d53)]
    fn reference_b3d92cf8f4eb9d53(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b3d92cf8f4eb9d53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7aea57888f86a602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7AEA57888F86A602,
        GROUP_NAME,
        "count_pcre_v_d_d_7aea57888f86a602"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7aea57888f86a602)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7aea57888f86a602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7aea57888f86a602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7aea57888f86a602)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7aea57888f86a602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7aea57888f86a602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7aea57888f86a602)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7aea57888f86a602)]
    #[bench::space_run(args = (8usize), setup = setup_native_7aea57888f86a602)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7aea57888f86a602)]
    #[bench::alternating(args = (10usize), setup = setup_native_7aea57888f86a602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7aea57888f86a602)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7aea57888f86a602)]
    fn native_7aea57888f86a602(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7aea57888f86a602"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7aea57888f86a602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7AEA57888F86A602, GROUP_NAME, "count_rust_v_d_d_7aea57888f86a602")]
    #[bench::empty(args = (0usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7aea57888f86a602)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7aea57888f86a602)]
    fn rust_7aea57888f86a602(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7aea57888f86a602"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7aea57888f86a602(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7AEA57888F86A602,
        GROUP_NAME,
        "count_rust_v_d_d_7aea57888f86a602"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7aea57888f86a602)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7aea57888f86a602)]
    fn reference_7aea57888f86a602(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7aea57888f86a602"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f688bd062f4121ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F688BD062F4121EC,
        GROUP_NAME,
        "count_pcre_d_1_5_d_f688bd062f4121ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f688bd062f4121ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f688bd062f4121ec)]
    fn native_f688bd062f4121ec(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f688bd062f4121ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f688bd062f4121ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F688BD062F4121EC,
        GROUP_NAME,
        "count_rust_d_1_5_d_f688bd062f4121ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f688bd062f4121ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f688bd062f4121ec)]
    fn rust_f688bd062f4121ec(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f688bd062f4121ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f688bd062f4121ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F688BD062F4121EC,
        GROUP_NAME,
        "count_rust_d_1_5_d_f688bd062f4121ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f688bd062f4121ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f688bd062f4121ec)]
    fn reference_f688bd062f4121ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f688bd062f4121ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04049b31c448629a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_04049B31C448629A,
        GROUP_NAME,
        "count_rust_d_d_d_rad_04049b31c448629a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_04049b31c448629a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04049b31c448629a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04049b31c448629a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04049b31c448629a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04049b31c448629a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04049b31c448629a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04049b31c448629a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04049b31c448629a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04049b31c448629a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04049b31c448629a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04049b31c448629a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04049b31c448629a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04049b31c448629a)]
    fn rust_04049b31c448629a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04049b31c448629a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04049b31c448629a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04049B31C448629A,
        GROUP_NAME,
        "count_rust_d_d_d_rad_04049b31c448629a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04049b31c448629a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04049b31c448629a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04049b31c448629a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04049b31c448629a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04049b31c448629a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04049b31c448629a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04049b31c448629a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04049b31c448629a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04049b31c448629a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04049b31c448629a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04049b31c448629a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04049b31c448629a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04049b31c448629a)]
    fn reference_04049b31c448629a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04049b31c448629a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb7cb46881806cfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB7CB46881806CFD,
        GROUP_NAME,
        "count_rust_repeating_linear_radial_coni_fb7cb46881806cfd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb7cb46881806cfd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb7cb46881806cfd)]
    fn rust_fb7cb46881806cfd(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb7cb46881806cfd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb7cb46881806cfd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB7CB46881806CFD,
        GROUP_NAME,
        "count_rust_repeating_linear_radial_coni_fb7cb46881806cfd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb7cb46881806cfd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb7cb46881806cfd)]
    fn reference_fb7cb46881806cfd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb7cb46881806cfd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b76dc095ff2ec64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B76DC095FF2EC64, GROUP_NAME, "count_rust_s_5b76dc095ff2ec64")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b76dc095ff2ec64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b76dc095ff2ec64)]
    fn rust_5b76dc095ff2ec64(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b76dc095ff2ec64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b76dc095ff2ec64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B76DC095FF2EC64,
        GROUP_NAME,
        "count_rust_s_5b76dc095ff2ec64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b76dc095ff2ec64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b76dc095ff2ec64)]
    fn reference_5b76dc095ff2ec64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b76dc095ff2ec64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eed61c968006a80e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EED61C968006A80E,
        GROUP_NAME,
        "count_pcre_so_deprecated_disabled_s_eed61c968006a80e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eed61c968006a80e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eed61c968006a80e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eed61c968006a80e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eed61c968006a80e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eed61c968006a80e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eed61c968006a80e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eed61c968006a80e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eed61c968006a80e)]
    #[bench::space_run(args = (8usize), setup = setup_native_eed61c968006a80e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eed61c968006a80e)]
    #[bench::alternating(args = (10usize), setup = setup_native_eed61c968006a80e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eed61c968006a80e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eed61c968006a80e)]
    fn native_eed61c968006a80e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eed61c968006a80e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eed61c968006a80e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EED61C968006A80E,
        GROUP_NAME,
        "count_rust_so_deprecated_disabled_s_eed61c968006a80e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eed61c968006a80e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eed61c968006a80e)]
    fn rust_eed61c968006a80e(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eed61c968006a80e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eed61c968006a80e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EED61C968006A80E,
        GROUP_NAME,
        "count_rust_so_deprecated_disabled_s_eed61c968006a80e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eed61c968006a80e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eed61c968006a80e)]
    fn reference_eed61c968006a80e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eed61c968006a80e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f17c77d5db59195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F17C77D5DB59195,
        GROUP_NAME,
        "count_pcre_sand_sreceived_safter_s_8f17c77d5db59195"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f17c77d5db59195)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f17c77d5db59195)]
    fn native_8f17c77d5db59195(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f17c77d5db59195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f17c77d5db59195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F17C77D5DB59195,
        GROUP_NAME,
        "count_rust_sand_sreceived_safter_s_8f17c77d5db59195"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f17c77d5db59195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f17c77d5db59195)]
    fn rust_8f17c77d5db59195(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f17c77d5db59195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f17c77d5db59195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F17C77D5DB59195,
        GROUP_NAME,
        "count_rust_sand_sreceived_safter_s_8f17c77d5db59195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f17c77d5db59195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f17c77d5db59195)]
    fn reference_8f17c77d5db59195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f17c77d5db59195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1034dc8a7e603c14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1034DC8A7E603C14,
        GROUP_NAME,
        "count_rust_settings_a_z_a_1034dc8a7e603c14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1034dc8a7e603c14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1034dc8a7e603c14)]
    fn rust_1034dc8a7e603c14(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1034dc8a7e603c14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1034dc8a7e603c14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1034DC8A7E603C14,
        GROUP_NAME,
        "count_rust_settings_a_z_a_1034dc8a7e603c14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1034dc8a7e603c14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1034dc8a7e603c14)]
    fn reference_1034dc8a7e603c14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1034dc8a7e603c14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f21a0b8d43487285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F21A0B8D43487285,
        GROUP_NAME,
        "count_pcre_5_5_5_d_f21a0b8d43487285"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::space_run(args = (8usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::alternating(args = (10usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f21a0b8d43487285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f21a0b8d43487285)]
    fn native_f21a0b8d43487285(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f21a0b8d43487285"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f21a0b8d43487285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F21A0B8D43487285,
        GROUP_NAME,
        "count_rust_5_5_5_d_f21a0b8d43487285"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f21a0b8d43487285)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f21a0b8d43487285)]
    fn rust_f21a0b8d43487285(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f21a0b8d43487285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f21a0b8d43487285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F21A0B8D43487285,
        GROUP_NAME,
        "count_rust_5_5_5_d_f21a0b8d43487285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f21a0b8d43487285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f21a0b8d43487285)]
    fn reference_f21a0b8d43487285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f21a0b8d43487285"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7bf4380e2b58a0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7BF4380E2B58A0E,
        GROUP_NAME,
        "count_pcre_pattern_b7bf4380e2b58a0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7bf4380e2b58a0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7bf4380e2b58a0e)]
    fn native_b7bf4380e2b58a0e(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7bf4380e2b58a0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7bf4380e2b58a0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7BF4380E2B58A0E,
        GROUP_NAME,
        "count_rust_pattern_b7bf4380e2b58a0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7bf4380e2b58a0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7bf4380e2b58a0e)]
    fn rust_b7bf4380e2b58a0e(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7bf4380e2b58a0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7bf4380e2b58a0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7BF4380E2B58A0E,
        GROUP_NAME,
        "count_rust_pattern_b7bf4380e2b58a0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7bf4380e2b58a0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7bf4380e2b58a0e)]
    fn reference_b7bf4380e2b58a0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7bf4380e2b58a0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8165cfdb1dba5b62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8165CFDB1DBA5B62,
        GROUP_NAME,
        "count_pcre_pattern_8165cfdb1dba5b62"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::space_run(args = (8usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::alternating(args = (10usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8165cfdb1dba5b62)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8165cfdb1dba5b62)]
    fn native_8165cfdb1dba5b62(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8165cfdb1dba5b62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8165cfdb1dba5b62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8165CFDB1DBA5B62,
        GROUP_NAME,
        "count_rust_pattern_8165cfdb1dba5b62"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8165cfdb1dba5b62)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8165cfdb1dba5b62)]
    fn rust_8165cfdb1dba5b62(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8165cfdb1dba5b62"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8165cfdb1dba5b62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8165CFDB1DBA5B62,
        GROUP_NAME,
        "count_rust_pattern_8165cfdb1dba5b62"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8165cfdb1dba5b62)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8165cfdb1dba5b62)]
    fn reference_8165cfdb1dba5b62(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8165cfdb1dba5b62"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3acdacb5a9411d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3ACDACB5A9411D1,
        GROUP_NAME,
        "count_rust_october_e3acdacb5a9411d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3acdacb5a9411d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3acdacb5a9411d1)]
    fn rust_e3acdacb5a9411d1(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3acdacb5a9411d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3acdacb5a9411d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3ACDACB5A9411D1,
        GROUP_NAME,
        "count_rust_october_e3acdacb5a9411d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3acdacb5a9411d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3acdacb5a9411d1)]
    fn reference_e3acdacb5a9411d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3acdacb5a9411d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a478544d7b61b3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A478544D7B61B3AE,
        GROUP_NAME,
        "count_pcre_x00_x20_a478544d7b61b3ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a478544d7b61b3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a478544d7b61b3ae)]
    fn native_a478544d7b61b3ae(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a478544d7b61b3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a478544d7b61b3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A478544D7B61B3AE,
        GROUP_NAME,
        "count_rust_x00_x20_a478544d7b61b3ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a478544d7b61b3ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a478544d7b61b3ae)]
    fn rust_a478544d7b61b3ae(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a478544d7b61b3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a478544d7b61b3ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A478544D7B61B3AE,
        GROUP_NAME,
        "count_rust_x00_x20_a478544d7b61b3ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a478544d7b61b3ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a478544d7b61b3ae)]
    fn reference_a478544d7b61b3ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a478544d7b61b3ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc32539c64f89a7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC32539C64F89A7D,
        GROUP_NAME,
        "count_pcre_pattern_fc32539c64f89a7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc32539c64f89a7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc32539c64f89a7d)]
    fn native_fc32539c64f89a7d(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc32539c64f89a7d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc32539c64f89a7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC32539C64F89A7D,
        GROUP_NAME,
        "count_rust_pattern_fc32539c64f89a7d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc32539c64f89a7d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc32539c64f89a7d)]
    fn rust_fc32539c64f89a7d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc32539c64f89a7d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc32539c64f89a7d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC32539C64F89A7D,
        GROUP_NAME,
        "count_rust_pattern_fc32539c64f89a7d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc32539c64f89a7d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc32539c64f89a7d)]
    fn reference_fc32539c64f89a7d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc32539c64f89a7d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2fa6f569bbb248d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2FA6F569BBB248D,
        GROUP_NAME,
        "count_pcre_r_n_blank_a_c2fa6f569bbb248d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2fa6f569bbb248d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2fa6f569bbb248d)]
    fn native_c2fa6f569bbb248d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2fa6f569bbb248d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2fa6f569bbb248d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2FA6F569BBB248D,
        GROUP_NAME,
        "count_rust_r_n_blank_a_c2fa6f569bbb248d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2fa6f569bbb248d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2fa6f569bbb248d)]
    fn rust_c2fa6f569bbb248d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2fa6f569bbb248d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2fa6f569bbb248d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2FA6F569BBB248D,
        GROUP_NAME,
        "count_rust_r_n_blank_a_c2fa6f569bbb248d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2fa6f569bbb248d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2fa6f569bbb248d)]
    fn reference_c2fa6f569bbb248d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2fa6f569bbb248d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bf78e77994bfc43e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BF78E77994BFC43E,
        GROUP_NAME,
        "count_pcre_https_pl_kotl_in_bf78e77994bfc43e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bf78e77994bfc43e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bf78e77994bfc43e)]
    fn native_bf78e77994bfc43e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bf78e77994bfc43e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf78e77994bfc43e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF78E77994BFC43E,
        GROUP_NAME,
        "count_rust_https_pl_kotl_in_bf78e77994bfc43e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf78e77994bfc43e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf78e77994bfc43e)]
    fn rust_bf78e77994bfc43e(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf78e77994bfc43e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf78e77994bfc43e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF78E77994BFC43E,
        GROUP_NAME,
        "count_rust_https_pl_kotl_in_bf78e77994bfc43e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf78e77994bfc43e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf78e77994bfc43e)]
    fn reference_bf78e77994bfc43e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf78e77994bfc43e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef5c5ffb98c28fe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EF5C5FFB98C28FE2, GROUP_NAME, "count_pcre_w_ef5c5ffb98c28fe2")]
    #[bench::empty(args = (0usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef5c5ffb98c28fe2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef5c5ffb98c28fe2)]
    fn native_ef5c5ffb98c28fe2(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef5c5ffb98c28fe2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef5c5ffb98c28fe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EF5C5FFB98C28FE2, GROUP_NAME, "count_rust_w_ef5c5ffb98c28fe2")]
    #[bench::empty(args = (0usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef5c5ffb98c28fe2)]
    fn rust_ef5c5ffb98c28fe2(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef5c5ffb98c28fe2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef5c5ffb98c28fe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF5C5FFB98C28FE2,
        GROUP_NAME,
        "count_rust_w_ef5c5ffb98c28fe2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef5c5ffb98c28fe2)]
    fn reference_ef5c5ffb98c28fe2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef5c5ffb98c28fe2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5958984cc13d42ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5958984CC13D42AC,
        GROUP_NAME,
        "count_pcre_lon_d_lat_d_5958984cc13d42ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5958984cc13d42ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5958984cc13d42ac)]
    fn native_5958984cc13d42ac(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5958984cc13d42ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5958984cc13d42ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5958984CC13D42AC,
        GROUP_NAME,
        "count_rust_lon_d_lat_d_5958984cc13d42ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5958984cc13d42ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5958984cc13d42ac)]
    fn rust_5958984cc13d42ac(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5958984cc13d42ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5958984cc13d42ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5958984CC13D42AC,
        GROUP_NAME,
        "count_rust_lon_d_lat_d_5958984cc13d42ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5958984cc13d42ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5958984cc13d42ac)]
    fn reference_5958984cc13d42ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5958984cc13d42ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_60fe59413395b015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_60FE59413395B015,
        GROUP_NAME,
        "count_pcre_github_com_org_repo_60fe59413395b015"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_60fe59413395b015)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_60fe59413395b015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_60fe59413395b015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_60fe59413395b015)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_60fe59413395b015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_60fe59413395b015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_60fe59413395b015)]
    #[bench::zero_run(args = (7usize), setup = setup_native_60fe59413395b015)]
    #[bench::space_run(args = (8usize), setup = setup_native_60fe59413395b015)]
    #[bench::newline_run(args = (9usize), setup = setup_native_60fe59413395b015)]
    #[bench::alternating(args = (10usize), setup = setup_native_60fe59413395b015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_60fe59413395b015)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_60fe59413395b015)]
    fn native_60fe59413395b015(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_60fe59413395b015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_60fe59413395b015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_60FE59413395B015,
        GROUP_NAME,
        "count_rust_github_com_org_repo_60fe59413395b015"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_60fe59413395b015)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_60fe59413395b015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_60fe59413395b015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_60fe59413395b015)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_60fe59413395b015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_60fe59413395b015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_60fe59413395b015)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_60fe59413395b015)]
    #[bench::space_run(args = (8usize), setup = setup_rust_60fe59413395b015)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_60fe59413395b015)]
    #[bench::alternating(args = (10usize), setup = setup_rust_60fe59413395b015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_60fe59413395b015)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_60fe59413395b015)]
    fn rust_60fe59413395b015(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_60fe59413395b015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_60fe59413395b015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_60FE59413395B015,
        GROUP_NAME,
        "count_rust_github_com_org_repo_60fe59413395b015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_60fe59413395b015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_60fe59413395b015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_60fe59413395b015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_60fe59413395b015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_60fe59413395b015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_60fe59413395b015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_60fe59413395b015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_60fe59413395b015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_60fe59413395b015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_60fe59413395b015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_60fe59413395b015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_60fe59413395b015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_60fe59413395b015)]
    fn reference_60fe59413395b015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_60fe59413395b015"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ed38b8008cd00ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_ED38B8008CD00FF2,
        GROUP_NAME,
        "count_pcre_gitlab_com_user_repo_ed38b8008cd00ff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::space_run(args = (8usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::alternating(args = (10usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ed38b8008cd00ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ed38b8008cd00ff2)]
    fn native_ed38b8008cd00ff2(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ed38b8008cd00ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ed38b8008cd00ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ED38B8008CD00FF2,
        GROUP_NAME,
        "count_rust_gitlab_com_user_repo_ed38b8008cd00ff2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ed38b8008cd00ff2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ed38b8008cd00ff2)]
    fn rust_ed38b8008cd00ff2(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ed38b8008cd00ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ed38b8008cd00ff2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ED38B8008CD00FF2,
        GROUP_NAME,
        "count_rust_gitlab_com_user_repo_ed38b8008cd00ff2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ed38b8008cd00ff2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ed38b8008cd00ff2)]
    fn reference_ed38b8008cd00ff2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ed38b8008cd00ff2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_890cbcfd6bb41091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_890CBCFD6BB41091,
        GROUP_NAME,
        "count_pcre_https_subdomain_w_netlify_890cbcfd6bb41091"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::zero_run(args = (7usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::space_run(args = (8usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::newline_run(args = (9usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::alternating(args = (10usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_890cbcfd6bb41091)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_890cbcfd6bb41091)]
    fn native_890cbcfd6bb41091(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_890cbcfd6bb41091"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_890cbcfd6bb41091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_890CBCFD6BB41091,
        GROUP_NAME,
        "count_rust_https_subdomain_w_netlify_890cbcfd6bb41091"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::space_run(args = (8usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::alternating(args = (10usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_890cbcfd6bb41091)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_890cbcfd6bb41091)]
    fn rust_890cbcfd6bb41091(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_890cbcfd6bb41091"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_890cbcfd6bb41091(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_890CBCFD6BB41091,
        GROUP_NAME,
        "count_rust_https_subdomain_w_netlify_890cbcfd6bb41091"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_890cbcfd6bb41091)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_890cbcfd6bb41091)]
    fn reference_890cbcfd6bb41091(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_890cbcfd6bb41091"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c5964c882c855015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C5964C882C855015,
        GROUP_NAME,
        "count_pcre_s_s_md5_c5964c882c855015"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c5964c882c855015)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c5964c882c855015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c5964c882c855015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c5964c882c855015)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c5964c882c855015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c5964c882c855015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c5964c882c855015)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c5964c882c855015)]
    #[bench::space_run(args = (8usize), setup = setup_native_c5964c882c855015)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c5964c882c855015)]
    #[bench::alternating(args = (10usize), setup = setup_native_c5964c882c855015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c5964c882c855015)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c5964c882c855015)]
    fn native_c5964c882c855015(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c5964c882c855015"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c5964c882c855015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C5964C882C855015,
        GROUP_NAME,
        "count_rust_s_s_md5_c5964c882c855015"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c5964c882c855015)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c5964c882c855015)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c5964c882c855015)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c5964c882c855015)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c5964c882c855015)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c5964c882c855015)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c5964c882c855015)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c5964c882c855015)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c5964c882c855015)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c5964c882c855015)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c5964c882c855015)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c5964c882c855015)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c5964c882c855015)]
    fn rust_c5964c882c855015(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c5964c882c855015"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c5964c882c855015(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C5964C882C855015,
        GROUP_NAME,
        "count_rust_s_s_md5_c5964c882c855015"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c5964c882c855015)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c5964c882c855015)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c5964c882c855015)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c5964c882c855015)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c5964c882c855015)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c5964c882c855015)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c5964c882c855015)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c5964c882c855015)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c5964c882c855015)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c5964c882c855015)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c5964c882c855015)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c5964c882c855015)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c5964c882c855015)]
    fn reference_c5964c882c855015(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c5964c882c855015"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fb8f07b1a6e6f4c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FB8F07B1A6E6F4C6,
        GROUP_NAME,
        "count_pcre_pattern_fb8f07b1a6e6f4c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fb8f07b1a6e6f4c6)]
    fn native_fb8f07b1a6e6f4c6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fb8f07b1a6e6f4c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fb8f07b1a6e6f4c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FB8F07B1A6E6F4C6,
        GROUP_NAME,
        "count_rust_pattern_fb8f07b1a6e6f4c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fb8f07b1a6e6f4c6)]
    fn rust_fb8f07b1a6e6f4c6(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fb8f07b1a6e6f4c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fb8f07b1a6e6f4c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FB8F07B1A6E6F4C6,
        GROUP_NAME,
        "count_rust_pattern_fb8f07b1a6e6f4c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fb8f07b1a6e6f4c6)]
    fn reference_fb8f07b1a6e6f4c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fb8f07b1a6e6f4c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09eb887e4b297065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09EB887E4B297065,
        GROUP_NAME,
        "count_pcre_https_stackoverflow_com_q_09eb887e4b297065"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09eb887e4b297065)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09eb887e4b297065)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09eb887e4b297065)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09eb887e4b297065)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09eb887e4b297065)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09eb887e4b297065)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09eb887e4b297065)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09eb887e4b297065)]
    #[bench::space_run(args = (8usize), setup = setup_native_09eb887e4b297065)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09eb887e4b297065)]
    #[bench::alternating(args = (10usize), setup = setup_native_09eb887e4b297065)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09eb887e4b297065)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09eb887e4b297065)]
    fn native_09eb887e4b297065(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09eb887e4b297065"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09eb887e4b297065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09EB887E4B297065,
        GROUP_NAME,
        "count_rust_https_stackoverflow_com_q_09eb887e4b297065"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09eb887e4b297065)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09eb887e4b297065)]
    fn rust_09eb887e4b297065(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09eb887e4b297065"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09eb887e4b297065(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09EB887E4B297065,
        GROUP_NAME,
        "count_rust_https_stackoverflow_com_q_09eb887e4b297065"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09eb887e4b297065)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09eb887e4b297065)]
    fn reference_09eb887e4b297065(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09eb887e4b297065"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_485acd9f4a5a4be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_485ACD9F4A5A4BE9,
        GROUP_NAME,
        "count_rust_s_0_9a_f_485acd9f4a5a4be9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_485acd9f4a5a4be9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_485acd9f4a5a4be9)]
    fn rust_485acd9f4a5a4be9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_485acd9f4a5a4be9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_485acd9f4a5a4be9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_485ACD9F4A5A4BE9,
        GROUP_NAME,
        "count_rust_s_0_9a_f_485acd9f4a5a4be9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_485acd9f4a5a4be9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_485acd9f4a5a4be9)]
    fn reference_485acd9f4a5a4be9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_485acd9f4a5a4be9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d459f8e9e613183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D459F8E9E613183,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6d459f8e9e613183"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d459f8e9e613183)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d459f8e9e613183)]
    fn rust_6d459f8e9e613183(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d459f8e9e613183"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d459f8e9e613183(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D459F8E9E613183,
        GROUP_NAME,
        "count_rust_a_za_z0_9_6d459f8e9e613183"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d459f8e9e613183)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d459f8e9e613183)]
    fn reference_6d459f8e9e613183(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d459f8e9e613183"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93eebf082b6e19fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93EEBF082B6E19FC,
        GROUP_NAME,
        "count_rust_https_github_com_phpstan_93eebf082b6e19fc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93eebf082b6e19fc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93eebf082b6e19fc)]
    fn rust_93eebf082b6e19fc(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93eebf082b6e19fc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93eebf082b6e19fc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93EEBF082B6E19FC,
        GROUP_NAME,
        "count_rust_https_github_com_phpstan_93eebf082b6e19fc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93eebf082b6e19fc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93eebf082b6e19fc)]
    fn reference_93eebf082b6e19fc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93eebf082b6e19fc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2b6887f4724ac441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2B6887F4724AC441,
        GROUP_NAME,
        "count_pcre_config_name_s_w_2b6887f4724ac441"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::space_run(args = (8usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::alternating(args = (10usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2b6887f4724ac441)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2b6887f4724ac441)]
    fn native_2b6887f4724ac441(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2b6887f4724ac441"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b6887f4724ac441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B6887F4724AC441,
        GROUP_NAME,
        "count_rust_config_name_s_w_2b6887f4724ac441"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b6887f4724ac441)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b6887f4724ac441)]
    fn rust_2b6887f4724ac441(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b6887f4724ac441"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b6887f4724ac441(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B6887F4724AC441,
        GROUP_NAME,
        "count_rust_config_name_s_w_2b6887f4724ac441"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b6887f4724ac441)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b6887f4724ac441)]
    fn reference_2b6887f4724ac441(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b6887f4724ac441"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3acd7ea824a915a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3ACD7EA824A915A6,
        GROUP_NAME,
        "count_pcre_ack_s_version_d_3acd7ea824a915a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3acd7ea824a915a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3acd7ea824a915a6)]
    fn native_3acd7ea824a915a6(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3acd7ea824a915a6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3acd7ea824a915a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3ACD7EA824A915A6,
        GROUP_NAME,
        "count_rust_ack_s_version_d_3acd7ea824a915a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3acd7ea824a915a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3acd7ea824a915a6)]
    fn rust_3acd7ea824a915a6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3acd7ea824a915a6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3acd7ea824a915a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3ACD7EA824A915A6,
        GROUP_NAME,
        "count_rust_ack_s_version_d_3acd7ea824a915a6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3acd7ea824a915a6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3acd7ea824a915a6)]
    fn reference_3acd7ea824a915a6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3acd7ea824a915a6"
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
                criterion::BenchmarkId::new(NATIVE_17798AADCEFE697B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17798aadcefe697b(regime);
                    bencher.iter(|| native_17798aadcefe697b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17798AADCEFE697B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17798aadcefe697b(regime);
                    bencher.iter(|| rust_17798aadcefe697b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17798AADCEFE697B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17798aadcefe697b(regime);
                    bencher.iter(|| reference_17798aadcefe697b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9328D7EE53B277D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9328d7ee53b277d9(regime);
                    bencher.iter(|| native_9328d7ee53b277d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9328D7EE53B277D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9328d7ee53b277d9(regime);
                    bencher.iter(|| rust_9328d7ee53b277d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9328D7EE53B277D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9328d7ee53b277d9(regime);
                    bencher.iter(|| reference_9328d7ee53b277d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B3D92CF8F4EB9D53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b3d92cf8f4eb9d53(regime);
                    bencher.iter(|| native_b3d92cf8f4eb9d53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B3D92CF8F4EB9D53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b3d92cf8f4eb9d53(regime);
                    bencher.iter(|| rust_b3d92cf8f4eb9d53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B3D92CF8F4EB9D53.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b3d92cf8f4eb9d53(regime);
                    bencher.iter(|| reference_b3d92cf8f4eb9d53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7AEA57888F86A602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7aea57888f86a602(regime);
                    bencher.iter(|| native_7aea57888f86a602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7AEA57888F86A602.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7aea57888f86a602(regime);
                    bencher.iter(|| rust_7aea57888f86a602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7AEA57888F86A602.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7aea57888f86a602(regime);
                    bencher.iter(|| reference_7aea57888f86a602(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F688BD062F4121EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f688bd062f4121ec(regime);
                    bencher.iter(|| native_f688bd062f4121ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F688BD062F4121EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f688bd062f4121ec(regime);
                    bencher.iter(|| rust_f688bd062f4121ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F688BD062F4121EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f688bd062f4121ec(regime);
                    bencher.iter(|| reference_f688bd062f4121ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04049B31C448629A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04049b31c448629a(regime);
                    bencher.iter(|| rust_04049b31c448629a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04049B31C448629A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04049b31c448629a(regime);
                    bencher.iter(|| reference_04049b31c448629a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB7CB46881806CFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb7cb46881806cfd(regime);
                    bencher.iter(|| rust_fb7cb46881806cfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB7CB46881806CFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb7cb46881806cfd(regime);
                    bencher.iter(|| reference_fb7cb46881806cfd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B76DC095FF2EC64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b76dc095ff2ec64(regime);
                    bencher.iter(|| rust_5b76dc095ff2ec64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B76DC095FF2EC64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b76dc095ff2ec64(regime);
                    bencher.iter(|| reference_5b76dc095ff2ec64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EED61C968006A80E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eed61c968006a80e(regime);
                    bencher.iter(|| native_eed61c968006a80e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EED61C968006A80E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eed61c968006a80e(regime);
                    bencher.iter(|| rust_eed61c968006a80e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EED61C968006A80E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eed61c968006a80e(regime);
                    bencher.iter(|| reference_eed61c968006a80e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F17C77D5DB59195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f17c77d5db59195(regime);
                    bencher.iter(|| native_8f17c77d5db59195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F17C77D5DB59195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f17c77d5db59195(regime);
                    bencher.iter(|| rust_8f17c77d5db59195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F17C77D5DB59195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f17c77d5db59195(regime);
                    bencher.iter(|| reference_8f17c77d5db59195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1034DC8A7E603C14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1034dc8a7e603c14(regime);
                    bencher.iter(|| rust_1034dc8a7e603c14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1034DC8A7E603C14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1034dc8a7e603c14(regime);
                    bencher.iter(|| reference_1034dc8a7e603c14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F21A0B8D43487285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f21a0b8d43487285(regime);
                    bencher.iter(|| native_f21a0b8d43487285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F21A0B8D43487285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f21a0b8d43487285(regime);
                    bencher.iter(|| rust_f21a0b8d43487285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F21A0B8D43487285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f21a0b8d43487285(regime);
                    bencher.iter(|| reference_f21a0b8d43487285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7BF4380E2B58A0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7bf4380e2b58a0e(regime);
                    bencher.iter(|| native_b7bf4380e2b58a0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7BF4380E2B58A0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7bf4380e2b58a0e(regime);
                    bencher.iter(|| rust_b7bf4380e2b58a0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7BF4380E2B58A0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7bf4380e2b58a0e(regime);
                    bencher.iter(|| reference_b7bf4380e2b58a0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8165CFDB1DBA5B62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8165cfdb1dba5b62(regime);
                    bencher.iter(|| native_8165cfdb1dba5b62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8165CFDB1DBA5B62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8165cfdb1dba5b62(regime);
                    bencher.iter(|| rust_8165cfdb1dba5b62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8165CFDB1DBA5B62.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8165cfdb1dba5b62(regime);
                    bencher.iter(|| reference_8165cfdb1dba5b62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3ACDACB5A9411D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3acdacb5a9411d1(regime);
                    bencher.iter(|| rust_e3acdacb5a9411d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3ACDACB5A9411D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3acdacb5a9411d1(regime);
                    bencher.iter(|| reference_e3acdacb5a9411d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A478544D7B61B3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a478544d7b61b3ae(regime);
                    bencher.iter(|| native_a478544d7b61b3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A478544D7B61B3AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a478544d7b61b3ae(regime);
                    bencher.iter(|| rust_a478544d7b61b3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A478544D7B61B3AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a478544d7b61b3ae(regime);
                    bencher.iter(|| reference_a478544d7b61b3ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC32539C64F89A7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc32539c64f89a7d(regime);
                    bencher.iter(|| native_fc32539c64f89a7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC32539C64F89A7D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc32539c64f89a7d(regime);
                    bencher.iter(|| rust_fc32539c64f89a7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC32539C64F89A7D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc32539c64f89a7d(regime);
                    bencher.iter(|| reference_fc32539c64f89a7d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2FA6F569BBB248D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2fa6f569bbb248d(regime);
                    bencher.iter(|| native_c2fa6f569bbb248d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2FA6F569BBB248D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2fa6f569bbb248d(regime);
                    bencher.iter(|| rust_c2fa6f569bbb248d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2FA6F569BBB248D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2fa6f569bbb248d(regime);
                    bencher.iter(|| reference_c2fa6f569bbb248d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BF78E77994BFC43E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bf78e77994bfc43e(regime);
                    bencher.iter(|| native_bf78e77994bfc43e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF78E77994BFC43E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf78e77994bfc43e(regime);
                    bencher.iter(|| rust_bf78e77994bfc43e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF78E77994BFC43E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf78e77994bfc43e(regime);
                    bencher.iter(|| reference_bf78e77994bfc43e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF5C5FFB98C28FE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef5c5ffb98c28fe2(regime);
                    bencher.iter(|| native_ef5c5ffb98c28fe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF5C5FFB98C28FE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef5c5ffb98c28fe2(regime);
                    bencher.iter(|| rust_ef5c5ffb98c28fe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF5C5FFB98C28FE2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef5c5ffb98c28fe2(regime);
                    bencher.iter(|| reference_ef5c5ffb98c28fe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5958984CC13D42AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5958984cc13d42ac(regime);
                    bencher.iter(|| native_5958984cc13d42ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5958984CC13D42AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5958984cc13d42ac(regime);
                    bencher.iter(|| rust_5958984cc13d42ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5958984CC13D42AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5958984cc13d42ac(regime);
                    bencher.iter(|| reference_5958984cc13d42ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_60FE59413395B015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_60fe59413395b015(regime);
                    bencher.iter(|| native_60fe59413395b015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_60FE59413395B015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_60fe59413395b015(regime);
                    bencher.iter(|| rust_60fe59413395b015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_60FE59413395B015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_60fe59413395b015(regime);
                    bencher.iter(|| reference_60fe59413395b015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_ED38B8008CD00FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ed38b8008cd00ff2(regime);
                    bencher.iter(|| native_ed38b8008cd00ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ED38B8008CD00FF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ed38b8008cd00ff2(regime);
                    bencher.iter(|| rust_ed38b8008cd00ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ED38B8008CD00FF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ed38b8008cd00ff2(regime);
                    bencher.iter(|| reference_ed38b8008cd00ff2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_890CBCFD6BB41091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_890cbcfd6bb41091(regime);
                    bencher.iter(|| native_890cbcfd6bb41091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_890CBCFD6BB41091.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_890cbcfd6bb41091(regime);
                    bencher.iter(|| rust_890cbcfd6bb41091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_890CBCFD6BB41091.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_890cbcfd6bb41091(regime);
                    bencher.iter(|| reference_890cbcfd6bb41091(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C5964C882C855015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c5964c882c855015(regime);
                    bencher.iter(|| native_c5964c882c855015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C5964C882C855015.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c5964c882c855015(regime);
                    bencher.iter(|| rust_c5964c882c855015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C5964C882C855015.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c5964c882c855015(regime);
                    bencher.iter(|| reference_c5964c882c855015(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FB8F07B1A6E6F4C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fb8f07b1a6e6f4c6(regime);
                    bencher.iter(|| native_fb8f07b1a6e6f4c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FB8F07B1A6E6F4C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fb8f07b1a6e6f4c6(regime);
                    bencher.iter(|| rust_fb8f07b1a6e6f4c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FB8F07B1A6E6F4C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fb8f07b1a6e6f4c6(regime);
                    bencher.iter(|| reference_fb8f07b1a6e6f4c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09EB887E4B297065.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09eb887e4b297065(regime);
                    bencher.iter(|| native_09eb887e4b297065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09EB887E4B297065.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09eb887e4b297065(regime);
                    bencher.iter(|| rust_09eb887e4b297065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09EB887E4B297065.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09eb887e4b297065(regime);
                    bencher.iter(|| reference_09eb887e4b297065(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_485ACD9F4A5A4BE9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_485acd9f4a5a4be9(regime);
                    bencher.iter(|| rust_485acd9f4a5a4be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_485ACD9F4A5A4BE9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_485acd9f4a5a4be9(regime);
                    bencher.iter(|| reference_485acd9f4a5a4be9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D459F8E9E613183.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d459f8e9e613183(regime);
                    bencher.iter(|| rust_6d459f8e9e613183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D459F8E9E613183.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d459f8e9e613183(regime);
                    bencher.iter(|| reference_6d459f8e9e613183(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93EEBF082B6E19FC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93eebf082b6e19fc(regime);
                    bencher.iter(|| rust_93eebf082b6e19fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93EEBF082B6E19FC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93eebf082b6e19fc(regime);
                    bencher.iter(|| reference_93eebf082b6e19fc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2B6887F4724AC441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2b6887f4724ac441(regime);
                    bencher.iter(|| native_2b6887f4724ac441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B6887F4724AC441.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b6887f4724ac441(regime);
                    bencher.iter(|| rust_2b6887f4724ac441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B6887F4724AC441.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b6887f4724ac441(regime);
                    bencher.iter(|| reference_2b6887f4724ac441(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3ACD7EA824A915A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3acd7ea824a915a6(regime);
                    bencher.iter(|| native_3acd7ea824a915a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3ACD7EA824A915A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3acd7ea824a915a6(regime);
                    bencher.iter(|| rust_3acd7ea824a915a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3ACD7EA824A915A6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3acd7ea824a915a6(regime);
                    bencher.iter(|| reference_3acd7ea824a915a6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_17798AADCEFE697B , RUST_17798AADCEFE697B , REFERENCE_17798AADCEFE697B , NATIVE_9328D7EE53B277D9 , RUST_9328D7EE53B277D9 , REFERENCE_9328D7EE53B277D9 , NATIVE_B3D92CF8F4EB9D53 , RUST_B3D92CF8F4EB9D53 , REFERENCE_B3D92CF8F4EB9D53 , NATIVE_7AEA57888F86A602 , RUST_7AEA57888F86A602 , REFERENCE_7AEA57888F86A602 , NATIVE_F688BD062F4121EC , RUST_F688BD062F4121EC , REFERENCE_F688BD062F4121EC , RUST_04049B31C448629A , REFERENCE_04049B31C448629A , RUST_FB7CB46881806CFD , REFERENCE_FB7CB46881806CFD , RUST_5B76DC095FF2EC64 , REFERENCE_5B76DC095FF2EC64 , NATIVE_EED61C968006A80E , RUST_EED61C968006A80E , REFERENCE_EED61C968006A80E , NATIVE_8F17C77D5DB59195 , RUST_8F17C77D5DB59195 , REFERENCE_8F17C77D5DB59195 , RUST_1034DC8A7E603C14 , REFERENCE_1034DC8A7E603C14 , NATIVE_F21A0B8D43487285 , RUST_F21A0B8D43487285 , REFERENCE_F21A0B8D43487285 , NATIVE_B7BF4380E2B58A0E , RUST_B7BF4380E2B58A0E , REFERENCE_B7BF4380E2B58A0E , NATIVE_8165CFDB1DBA5B62 , RUST_8165CFDB1DBA5B62 , REFERENCE_8165CFDB1DBA5B62 , RUST_E3ACDACB5A9411D1 , REFERENCE_E3ACDACB5A9411D1 , NATIVE_A478544D7B61B3AE , RUST_A478544D7B61B3AE , REFERENCE_A478544D7B61B3AE , NATIVE_FC32539C64F89A7D , RUST_FC32539C64F89A7D , REFERENCE_FC32539C64F89A7D , NATIVE_C2FA6F569BBB248D , RUST_C2FA6F569BBB248D , REFERENCE_C2FA6F569BBB248D , NATIVE_BF78E77994BFC43E , RUST_BF78E77994BFC43E , REFERENCE_BF78E77994BFC43E , NATIVE_EF5C5FFB98C28FE2 , RUST_EF5C5FFB98C28FE2 , REFERENCE_EF5C5FFB98C28FE2 , NATIVE_5958984CC13D42AC , RUST_5958984CC13D42AC , REFERENCE_5958984CC13D42AC , NATIVE_60FE59413395B015 , RUST_60FE59413395B015 , REFERENCE_60FE59413395B015 , NATIVE_ED38B8008CD00FF2 , RUST_ED38B8008CD00FF2 , REFERENCE_ED38B8008CD00FF2 , NATIVE_890CBCFD6BB41091 , RUST_890CBCFD6BB41091 , REFERENCE_890CBCFD6BB41091 , NATIVE_C5964C882C855015 , RUST_C5964C882C855015 , REFERENCE_C5964C882C855015 , NATIVE_FB8F07B1A6E6F4C6 , RUST_FB8F07B1A6E6F4C6 , REFERENCE_FB8F07B1A6E6F4C6 , NATIVE_09EB887E4B297065 , RUST_09EB887E4B297065 , REFERENCE_09EB887E4B297065 , RUST_485ACD9F4A5A4BE9 , REFERENCE_485ACD9F4A5A4BE9 , RUST_6D459F8E9E613183 , REFERENCE_6D459F8E9E613183 , RUST_93EEBF082B6E19FC , REFERENCE_93EEBF082B6E19FC , NATIVE_2B6887F4724AC441 , RUST_2B6887F4724AC441 , REFERENCE_2B6887F4724AC441 , NATIVE_3ACD7EA824A915A6 , RUST_3ACD7EA824A915A6 , REFERENCE_3ACD7EA824A915A6] , } , } ,);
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
