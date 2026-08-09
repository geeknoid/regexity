//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_015";
regexity::regex!(Native0, "begin trees;(.+)(end;)?", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "begin trees;(.+)(end;)?", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "//([^:/]+)[:/]?", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "//([^:/]+)[:/]?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "<link([^<>]+)/?>", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "<link([^<>]+)/?>", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "/gems/([^/]+)-(\\d+\\.\\d+[^/]*?)(?:-java)?/",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "/gems/([^/]+)-(\\d+\\.\\d+[^/]*?)(?:-java)?/",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "CentOS (\\w+) (\\d+)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "CentOS (\\w+) (\\d+)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "-mmacosx-version-min=(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "-mmacosx-version-min=(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(
    Native6,
    "github\\.com/(?<user>[^/]+)/(?<repo>[^/]+).*",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Rust6,
    "github\\.com/(?<user>[^/]+)/(?<repo>[^/]+).*",
    dialect = Rust
);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "bitbucket\\.org/([^/]+)/([^/]+)/commits/([a-f0-9]+)/raw",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "bitbucket\\.org/([^/]+)/([^/]+)/commits/([a-f0-9]+)/raw",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "Spam: (\\S+) ; (\\S+) / (\\S+)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "Spam: (\\S+) ; (\\S+) / (\\S+)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "http://(\\S+):(\\S+)\\@(\\S+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "http://(\\S+):(\\S+)\\@(\\S+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "irtt version: (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "irtt version: (\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "new VersionId\\('(\\d+)\\.(\\d+)\\.(\\d+)'",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "new VersionId\\('(\\d+)\\.(\\d+)\\.(\\d+)'",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "decimal\\((\\d+),(\\d+)\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "decimal\\((\\d+),(\\d+)\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\"([^=]+)=(.+)\"", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\"([^=]+)=(.+)\"", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\=\\?(.+)\\?Q\\?(.+)\\?\\=", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\=\\?(.+)\\?Q\\?(.+)\\?\\=", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "<pre><code class=\"(\\w+)\">(.*?)</code></pre>",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "<pre><code class=\"(\\w+)\">(.*?)</code></pre>",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "line (\\d+):(.*)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "line (\\d+):(.*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "/track=(?<id>\\d+)/", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "/track=(?<id>\\d+)/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "\\[\\&\\&NHX\\:(\\S+)\\]", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "\\[\\&\\&NHX\\:(\\S+)\\]", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[<sup>(\\d+)\\]<\\/sup>", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[<sup>(\\d+)\\]<\\/sup>", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "with unique index '([^']+)'", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "with unique index '([^']+)'", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "_(\\d+)_delta\\.php", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "_(\\d+)_delta\\.php", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\\"([^\\\"]+)\\\"", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\\"([^\\\"]+)\\\"", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "url\\(([^\\)]+)\\)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "url\\(([^\\)]+)\\)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\[([-\\w]+)\\]", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\[([-\\w]+)\\]", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "FLAGS \\(([^)]+)\\)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "FLAGS \\(([^)]+)\\)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "Undefined prefix ([^ ]+) found", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "Undefined prefix ([^ ]+) found", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\*\\|(\\w+)\\|\\*", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\*\\|(\\w+)\\|\\*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\{\\{([^:\\}]+)\\}\\}", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\{\\{([^:\\}]+)\\}\\}", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Using (\\S+) networks", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Using (\\S+) networks", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "clone=\"(\\S+)\"", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "clone=\"(\\S+)\"", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\[([^\\]]+)\\]", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\[([^\\]]+)\\]", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 13101usize,
        id: "5933f32752147cb4",
        pattern: "begin trees;(.+)(end;)?",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/nexus.pm",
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
        index: 3587usize,
        id: "ca57d0f6fc4285a8",
        pattern: "//([^:/]+)[:/]?",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Mailer.pm",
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
        index: 4415usize,
        id: "ff72d68bbf7cbfdb",
        pattern: "<link([^<>]+)/?>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-oembed.php",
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
        index: 3633usize,
        id: "75ec95c28234034b",
        pattern: "/gems/([^/]+)-(\\d+\\.\\d+[^/]*?)(?:-java)?/",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/.buildkite/scripts/snyk/artifact-scan/extract_versions.rb",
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
        index: 4765usize,
        id: "0060cf51bac5ed80",
        pattern: "CentOS (\\w+) (\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 3400usize,
        id: "14319010fc443d59",
        pattern: "-mmacosx-version-min=(\\d+)\\.(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/shims/super/cc",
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
        index: 13333usize,
        id: "7c9377daddb91d80",
        pattern: "github\\.com/(?<user>[^/]+)/(?<repo>[^/]+).*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/formula_creator.rb",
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
        index: 13107usize,
        id: "53078d28347a0113",
        pattern: "bitbucket\\.org/([^/]+)/([^/]+)/commits/([a-f0-9]+)/raw",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 5168usize,
        id: "0cffd52369b14e83",
        pattern: "Spam: (\\S+) ; (\\S+) / (\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/Client.pm",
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
        index: 13369usize,
        id: "61801c674106b0dc",
        pattern: "http://(\\S+):(\\S+)\\@(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Root/HTTPget.pm",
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
        index: 13487usize,
        id: "fffcdbeebb82c628",
        pattern: "irtt version: (\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/IRTT.pm",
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
        index: 13577usize,
        id: "50ad59ed44e9e30c",
        pattern: "new VersionId\\('(\\d+)\\.(\\d+)\\.(\\d+)'",
        engine: "PHP PCRE2",
        url: "https://github.com/sebastianbergmann/phpunit/blob/20921d932420dd756331a2cae657b7b528933c4d/build/scripts/prepare-patch-release.php",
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
        index: 13194usize,
        id: "6e7c8465a9dc6c73",
        pattern: "decimal\\((\\d+),(\\d+)\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/contrib/bzdbcopy.pl",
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
        index: 270usize,
        id: "dee23f34a73cba11",
        pattern: "\"([^=]+)=(.+)\"",
        engine: "Perl Regexp",
        url: "https://github.com/sullo/nikto/blob/312645d873478a77986627ab1fc8cffe595e85d4/program/nikto.pl",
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
        index: 6929usize,
        id: "e1b9e9a52ccb12ae",
        pattern: "\\=\\?(.+)\\?Q\\?(.+)\\?\\=",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 4442usize,
        id: "520b5e1e7605bbf7",
        pattern: "<pre><code class=\"(\\w+)\">(.*?)</code></pre>",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/agent_session_renderers/markdown_renderer.rb",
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
        index: 13516usize,
        id: "7c92df1f79aefae8",
        pattern: "line (\\d+):(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve.php",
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
        index: 3670usize,
        id: "0227124ce7198f6d",
        pattern: "/track=(?<id>\\d+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/bandcamp_tag.rb",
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
        index: 7414usize,
        id: "059a4e78645f30ae",
        pattern: "\\[\\&\\&NHX\\:(\\S+)\\]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/NewickParser.pm",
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
        index: 7376usize,
        id: "08e87b845cd357f4",
        pattern: "\\[<sup>(\\d+)\\]<\\/sup>",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/guides/rails_guides/markdown/renderer.rb",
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
        index: 13913usize,
        id: "09a2f058d0a6cc6f",
        pattern: "with unique index '([^']+)'",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/SqlServerConnection.php",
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
        index: 12980usize,
        id: "0e47d0ff59d1314b",
        pattern: "_(\\d+)_delta\\.php",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/bin/stubs/gen_callmap.php",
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
        index: 6228usize,
        id: "0efce6886f0302f7",
        pattern: "\\\"([^\\\"]+)\\\"",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Tools/ComplexTypeTool.php",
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
        index: 13850usize,
        id: "1b91f66e285c7f24",
        pattern: "url\\(([^\\)]+)\\)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/Template.pm",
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
        index: 7337usize,
        id: "2de65d669ca9eb0b",
        pattern: "\\[([-\\w]+)\\]",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/file_serving/configuration/parser.rb",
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
        index: 4835usize,
        id: "369ac28b38616124",
        pattern: "FLAGS \\(([^)]+)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 5214usize,
        id: "3b27a58dca807ac3",
        pattern: "Undefined prefix ([^ ]+) found",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/xml.rb",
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
        index: 6570usize,
        id: "3e3a2eabf7cf44ba",
        pattern: "\\*\\|(\\w+)\\|\\*",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/email.rb",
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
        index: 8508usize,
        id: "4df3e44a0e78466a",
        pattern: "\\{\\{([^:\\}]+)\\}\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/cms/traits/ParsableController.php",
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
        index: 5223usize,
        id: "511e938eb3c2e2ed",
        pattern: "Using (\\S+) networks",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/TargetP.pm",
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
        index: 13152usize,
        id: "583fd89c9b7dc5e0",
        pattern: "clone=\"(\\S+)\"",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Index/GenBank.pm",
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
        index: 7354usize,
        id: "5c030fc5985d291e",
        pattern: "\\[([^\\]]+)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Database/Query/Grammars/PostgresGrammar.php",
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
    fn setup_rust_5933f32752147cb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5933F32752147CB4,
        GROUP_NAME,
        "count_rust_begin_trees_end_5933f32752147cb4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5933f32752147cb4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5933f32752147cb4)]
    fn rust_5933f32752147cb4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5933f32752147cb4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5933f32752147cb4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5933F32752147CB4,
        GROUP_NAME,
        "count_rust_begin_trees_end_5933f32752147cb4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5933f32752147cb4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5933f32752147cb4)]
    fn reference_5933f32752147cb4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5933f32752147cb4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca57d0f6fc4285a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA57D0F6FC4285A8,
        GROUP_NAME,
        "count_rust_pattern_ca57d0f6fc4285a8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca57d0f6fc4285a8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca57d0f6fc4285a8)]
    fn rust_ca57d0f6fc4285a8(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca57d0f6fc4285a8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca57d0f6fc4285a8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA57D0F6FC4285A8,
        GROUP_NAME,
        "count_rust_pattern_ca57d0f6fc4285a8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca57d0f6fc4285a8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca57d0f6fc4285a8)]
    fn reference_ca57d0f6fc4285a8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca57d0f6fc4285a8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff72d68bbf7cbfdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FF72D68BBF7CBFDB, GROUP_NAME, "count_rust_link_ff72d68bbf7cbfdb")]
    #[bench::empty(args = (0usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff72d68bbf7cbfdb)]
    fn rust_ff72d68bbf7cbfdb(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff72d68bbf7cbfdb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff72d68bbf7cbfdb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF72D68BBF7CBFDB,
        GROUP_NAME,
        "count_rust_link_ff72d68bbf7cbfdb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff72d68bbf7cbfdb)]
    fn reference_ff72d68bbf7cbfdb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff72d68bbf7cbfdb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_75ec95c28234034b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_75EC95C28234034B,
        GROUP_NAME,
        "count_pcre_gems_d_d_java_75ec95c28234034b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_75ec95c28234034b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_75ec95c28234034b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_75ec95c28234034b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_75ec95c28234034b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_75ec95c28234034b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_75ec95c28234034b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_75ec95c28234034b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_75ec95c28234034b)]
    #[bench::space_run(args = (8usize), setup = setup_native_75ec95c28234034b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_75ec95c28234034b)]
    #[bench::alternating(args = (10usize), setup = setup_native_75ec95c28234034b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_75ec95c28234034b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_75ec95c28234034b)]
    fn native_75ec95c28234034b(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_75ec95c28234034b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_75ec95c28234034b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_75EC95C28234034B,
        GROUP_NAME,
        "count_rust_gems_d_d_java_75ec95c28234034b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_75ec95c28234034b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_75ec95c28234034b)]
    fn rust_75ec95c28234034b(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_75ec95c28234034b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_75ec95c28234034b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_75EC95C28234034B,
        GROUP_NAME,
        "count_rust_gems_d_d_java_75ec95c28234034b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_75ec95c28234034b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_75ec95c28234034b)]
    fn reference_75ec95c28234034b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_75ec95c28234034b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0060cf51bac5ed80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0060CF51BAC5ED80,
        GROUP_NAME,
        "count_pcre_centos_w_d_0060cf51bac5ed80"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::space_run(args = (8usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::alternating(args = (10usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0060cf51bac5ed80)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0060cf51bac5ed80)]
    fn native_0060cf51bac5ed80(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0060cf51bac5ed80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0060cf51bac5ed80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0060CF51BAC5ED80,
        GROUP_NAME,
        "count_rust_centos_w_d_0060cf51bac5ed80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0060cf51bac5ed80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0060cf51bac5ed80)]
    fn rust_0060cf51bac5ed80(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0060cf51bac5ed80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0060cf51bac5ed80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0060CF51BAC5ED80,
        GROUP_NAME,
        "count_rust_centos_w_d_0060cf51bac5ed80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0060cf51bac5ed80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0060cf51bac5ed80)]
    fn reference_0060cf51bac5ed80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0060cf51bac5ed80"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14319010fc443d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14319010FC443D59,
        GROUP_NAME,
        "count_pcre_mmacosx_version_min_d_14319010fc443d59"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14319010fc443d59)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14319010fc443d59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14319010fc443d59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14319010fc443d59)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14319010fc443d59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14319010fc443d59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14319010fc443d59)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14319010fc443d59)]
    #[bench::space_run(args = (8usize), setup = setup_native_14319010fc443d59)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14319010fc443d59)]
    #[bench::alternating(args = (10usize), setup = setup_native_14319010fc443d59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14319010fc443d59)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14319010fc443d59)]
    fn native_14319010fc443d59(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14319010fc443d59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_14319010fc443d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_14319010FC443D59,
        GROUP_NAME,
        "count_rust_mmacosx_version_min_d_14319010fc443d59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_14319010fc443d59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_14319010fc443d59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_14319010fc443d59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_14319010fc443d59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_14319010fc443d59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_14319010fc443d59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_14319010fc443d59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_14319010fc443d59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_14319010fc443d59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_14319010fc443d59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_14319010fc443d59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_14319010fc443d59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_14319010fc443d59)]
    fn rust_14319010fc443d59(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_14319010fc443d59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_14319010fc443d59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_14319010FC443D59,
        GROUP_NAME,
        "count_rust_mmacosx_version_min_d_14319010fc443d59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_14319010fc443d59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_14319010fc443d59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_14319010fc443d59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_14319010fc443d59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_14319010fc443d59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_14319010fc443d59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_14319010fc443d59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_14319010fc443d59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_14319010fc443d59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_14319010fc443d59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_14319010fc443d59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_14319010fc443d59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_14319010fc443d59)]
    fn reference_14319010fc443d59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_14319010fc443d59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c9377daddb91d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C9377DADDB91D80,
        GROUP_NAME,
        "count_rust_github_com_user_repo_7c9377daddb91d80"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c9377daddb91d80)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c9377daddb91d80)]
    fn rust_7c9377daddb91d80(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c9377daddb91d80"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c9377daddb91d80(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C9377DADDB91D80,
        GROUP_NAME,
        "count_rust_github_com_user_repo_7c9377daddb91d80"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c9377daddb91d80)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c9377daddb91d80)]
    fn reference_7c9377daddb91d80(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c9377daddb91d80"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_53078d28347a0113(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_53078D28347A0113,
        GROUP_NAME,
        "count_rust_bitbucket_org_commits_a_53078d28347a0113"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_53078d28347a0113)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_53078d28347a0113)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_53078d28347a0113)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_53078d28347a0113)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_53078d28347a0113)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_53078d28347a0113)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_53078d28347a0113)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_53078d28347a0113)]
    #[bench::space_run(args = (8usize), setup = setup_rust_53078d28347a0113)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_53078d28347a0113)]
    #[bench::alternating(args = (10usize), setup = setup_rust_53078d28347a0113)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_53078d28347a0113)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_53078d28347a0113)]
    fn rust_53078d28347a0113(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_53078d28347a0113"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_53078d28347a0113(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_53078D28347A0113,
        GROUP_NAME,
        "count_rust_bitbucket_org_commits_a_53078d28347a0113"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_53078d28347a0113)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_53078d28347a0113)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_53078d28347a0113)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_53078d28347a0113)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_53078d28347a0113)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_53078d28347a0113)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_53078d28347a0113)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_53078d28347a0113)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_53078d28347a0113)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_53078d28347a0113)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_53078d28347a0113)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_53078d28347a0113)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_53078d28347a0113)]
    fn reference_53078d28347a0113(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_53078d28347a0113"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cffd52369b14e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0CFFD52369B14E83,
        GROUP_NAME,
        "count_pcre_spam_s_s_s_0cffd52369b14e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cffd52369b14e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cffd52369b14e83)]
    fn native_0cffd52369b14e83(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cffd52369b14e83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cffd52369b14e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0CFFD52369B14E83,
        GROUP_NAME,
        "count_rust_spam_s_s_s_0cffd52369b14e83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cffd52369b14e83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cffd52369b14e83)]
    fn rust_0cffd52369b14e83(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cffd52369b14e83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cffd52369b14e83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CFFD52369B14E83,
        GROUP_NAME,
        "count_rust_spam_s_s_s_0cffd52369b14e83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cffd52369b14e83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cffd52369b14e83)]
    fn reference_0cffd52369b14e83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cffd52369b14e83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_61801c674106b0dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_61801C674106B0DC,
        GROUP_NAME,
        "count_pcre_http_s_s_s_61801c674106b0dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_61801c674106b0dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_61801c674106b0dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_61801c674106b0dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_61801c674106b0dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_61801c674106b0dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_61801c674106b0dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_61801c674106b0dc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_61801c674106b0dc)]
    #[bench::space_run(args = (8usize), setup = setup_native_61801c674106b0dc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_61801c674106b0dc)]
    #[bench::alternating(args = (10usize), setup = setup_native_61801c674106b0dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_61801c674106b0dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_61801c674106b0dc)]
    fn native_61801c674106b0dc(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_61801c674106b0dc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61801c674106b0dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61801C674106B0DC,
        GROUP_NAME,
        "count_rust_http_s_s_s_61801c674106b0dc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61801c674106b0dc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61801c674106b0dc)]
    fn rust_61801c674106b0dc(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61801c674106b0dc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61801c674106b0dc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61801C674106B0DC,
        GROUP_NAME,
        "count_rust_http_s_s_s_61801c674106b0dc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61801c674106b0dc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61801c674106b0dc)]
    fn reference_61801c674106b0dc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61801c674106b0dc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fffcdbeebb82c628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FFFCDBEEBB82C628,
        GROUP_NAME,
        "count_pcre_irtt_version_d_d_fffcdbeebb82c628"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::space_run(args = (8usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::alternating(args = (10usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fffcdbeebb82c628)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fffcdbeebb82c628)]
    fn native_fffcdbeebb82c628(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fffcdbeebb82c628"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fffcdbeebb82c628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFFCDBEEBB82C628,
        GROUP_NAME,
        "count_rust_irtt_version_d_d_fffcdbeebb82c628"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fffcdbeebb82c628)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fffcdbeebb82c628)]
    fn rust_fffcdbeebb82c628(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fffcdbeebb82c628"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fffcdbeebb82c628(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFFCDBEEBB82C628,
        GROUP_NAME,
        "count_rust_irtt_version_d_d_fffcdbeebb82c628"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fffcdbeebb82c628)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fffcdbeebb82c628)]
    fn reference_fffcdbeebb82c628(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fffcdbeebb82c628"
        );
        std::hint::black_box(result)
    }
    fn setup_native_50ad59ed44e9e30c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_50AD59ED44E9E30C,
        GROUP_NAME,
        "count_pcre_new_versionid_d_d_50ad59ed44e9e30c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::space_run(args = (8usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::alternating(args = (10usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_50ad59ed44e9e30c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_50ad59ed44e9e30c)]
    fn native_50ad59ed44e9e30c(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_50ad59ed44e9e30c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50ad59ed44e9e30c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50AD59ED44E9E30C,
        GROUP_NAME,
        "count_rust_new_versionid_d_d_50ad59ed44e9e30c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50ad59ed44e9e30c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50ad59ed44e9e30c)]
    fn rust_50ad59ed44e9e30c(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50ad59ed44e9e30c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50ad59ed44e9e30c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50AD59ED44E9E30C,
        GROUP_NAME,
        "count_rust_new_versionid_d_d_50ad59ed44e9e30c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50ad59ed44e9e30c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50ad59ed44e9e30c)]
    fn reference_50ad59ed44e9e30c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50ad59ed44e9e30c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6e7c8465a9dc6c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6E7C8465A9DC6C73,
        GROUP_NAME,
        "count_pcre_decimal_d_d_6e7c8465a9dc6c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::space_run(args = (8usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::alternating(args = (10usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6e7c8465a9dc6c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6e7c8465a9dc6c73)]
    fn native_6e7c8465a9dc6c73(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6e7c8465a9dc6c73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6e7c8465a9dc6c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6E7C8465A9DC6C73,
        GROUP_NAME,
        "count_rust_decimal_d_d_6e7c8465a9dc6c73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6e7c8465a9dc6c73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6e7c8465a9dc6c73)]
    fn rust_6e7c8465a9dc6c73(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6e7c8465a9dc6c73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6e7c8465a9dc6c73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6E7C8465A9DC6C73,
        GROUP_NAME,
        "count_rust_decimal_d_d_6e7c8465a9dc6c73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6e7c8465a9dc6c73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6e7c8465a9dc6c73)]
    fn reference_6e7c8465a9dc6c73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6e7c8465a9dc6c73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dee23f34a73cba11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DEE23F34A73CBA11,
        GROUP_NAME,
        "count_pcre_pattern_dee23f34a73cba11"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::space_run(args = (8usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::alternating(args = (10usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dee23f34a73cba11)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dee23f34a73cba11)]
    fn native_dee23f34a73cba11(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dee23f34a73cba11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dee23f34a73cba11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DEE23F34A73CBA11,
        GROUP_NAME,
        "count_rust_pattern_dee23f34a73cba11"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dee23f34a73cba11)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dee23f34a73cba11)]
    fn rust_dee23f34a73cba11(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dee23f34a73cba11"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dee23f34a73cba11(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DEE23F34A73CBA11,
        GROUP_NAME,
        "count_rust_pattern_dee23f34a73cba11"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dee23f34a73cba11)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dee23f34a73cba11)]
    fn reference_dee23f34a73cba11(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dee23f34a73cba11"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e1b9e9a52ccb12ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_E1B9E9A52CCB12AE, GROUP_NAME, "count_rust_q_e1b9e9a52ccb12ae")]
    #[bench::empty(args = (0usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e1b9e9a52ccb12ae)]
    fn rust_e1b9e9a52ccb12ae(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e1b9e9a52ccb12ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e1b9e9a52ccb12ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E1B9E9A52CCB12AE,
        GROUP_NAME,
        "count_rust_q_e1b9e9a52ccb12ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e1b9e9a52ccb12ae)]
    fn reference_e1b9e9a52ccb12ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e1b9e9a52ccb12ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_520b5e1e7605bbf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_520B5E1E7605BBF7,
        GROUP_NAME,
        "count_pcre_pre_code_class_w_520b5e1e7605bbf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_520b5e1e7605bbf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_520b5e1e7605bbf7)]
    fn native_520b5e1e7605bbf7(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_520b5e1e7605bbf7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_520b5e1e7605bbf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_520B5E1E7605BBF7,
        GROUP_NAME,
        "count_rust_pre_code_class_w_520b5e1e7605bbf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_520b5e1e7605bbf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_520b5e1e7605bbf7)]
    fn rust_520b5e1e7605bbf7(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_520b5e1e7605bbf7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_520b5e1e7605bbf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_520B5E1E7605BBF7,
        GROUP_NAME,
        "count_rust_pre_code_class_w_520b5e1e7605bbf7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_520b5e1e7605bbf7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_520b5e1e7605bbf7)]
    fn reference_520b5e1e7605bbf7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_520b5e1e7605bbf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c92df1f79aefae8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7C92DF1F79AEFAE8,
        GROUP_NAME,
        "count_pcre_line_d_7c92df1f79aefae8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c92df1f79aefae8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c92df1f79aefae8)]
    fn native_7c92df1f79aefae8(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c92df1f79aefae8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c92df1f79aefae8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C92DF1F79AEFAE8,
        GROUP_NAME,
        "count_rust_line_d_7c92df1f79aefae8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c92df1f79aefae8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c92df1f79aefae8)]
    fn rust_7c92df1f79aefae8(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c92df1f79aefae8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c92df1f79aefae8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C92DF1F79AEFAE8,
        GROUP_NAME,
        "count_rust_line_d_7c92df1f79aefae8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c92df1f79aefae8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c92df1f79aefae8)]
    fn reference_7c92df1f79aefae8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c92df1f79aefae8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0227124ce7198f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0227124CE7198F6D,
        GROUP_NAME,
        "count_pcre_track_id_d_0227124ce7198f6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0227124ce7198f6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0227124ce7198f6d)]
    fn native_0227124ce7198f6d(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0227124ce7198f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0227124ce7198f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0227124CE7198F6D,
        GROUP_NAME,
        "count_rust_track_id_d_0227124ce7198f6d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0227124ce7198f6d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0227124ce7198f6d)]
    fn rust_0227124ce7198f6d(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0227124ce7198f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0227124ce7198f6d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0227124CE7198F6D,
        GROUP_NAME,
        "count_rust_track_id_d_0227124ce7198f6d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0227124ce7198f6d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0227124ce7198f6d)]
    fn reference_0227124ce7198f6d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0227124ce7198f6d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_059a4e78645f30ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_059A4E78645F30AE, GROUP_NAME, "count_rust_nhx_s_059a4e78645f30ae")]
    #[bench::empty(args = (0usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_059a4e78645f30ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_059a4e78645f30ae)]
    fn rust_059a4e78645f30ae(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_059a4e78645f30ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_059a4e78645f30ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_059A4E78645F30AE,
        GROUP_NAME,
        "count_rust_nhx_s_059a4e78645f30ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_059a4e78645f30ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_059a4e78645f30ae)]
    fn reference_059a4e78645f30ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_059a4e78645f30ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_08e87b845cd357f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_08E87B845CD357F4,
        GROUP_NAME,
        "count_pcre_sup_d_sup_08e87b845cd357f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_08e87b845cd357f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_08e87b845cd357f4)]
    fn native_08e87b845cd357f4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_08e87b845cd357f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08e87b845cd357f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08E87B845CD357F4,
        GROUP_NAME,
        "count_rust_sup_d_sup_08e87b845cd357f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08e87b845cd357f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08e87b845cd357f4)]
    fn rust_08e87b845cd357f4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08e87b845cd357f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08e87b845cd357f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08E87B845CD357F4,
        GROUP_NAME,
        "count_rust_sup_d_sup_08e87b845cd357f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08e87b845cd357f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08e87b845cd357f4)]
    fn reference_08e87b845cd357f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08e87b845cd357f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09a2f058d0a6cc6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_09A2F058D0A6CC6F,
        GROUP_NAME,
        "count_rust_with_unique_index_09a2f058d0a6cc6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09a2f058d0a6cc6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09a2f058d0a6cc6f)]
    fn rust_09a2f058d0a6cc6f(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09a2f058d0a6cc6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09a2f058d0a6cc6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09A2F058D0A6CC6F,
        GROUP_NAME,
        "count_rust_with_unique_index_09a2f058d0a6cc6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09a2f058d0a6cc6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09a2f058d0a6cc6f)]
    fn reference_09a2f058d0a6cc6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09a2f058d0a6cc6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0e47d0ff59d1314b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0E47D0FF59D1314B,
        GROUP_NAME,
        "count_pcre_d_delta_php_0e47d0ff59d1314b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0e47d0ff59d1314b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0e47d0ff59d1314b)]
    fn native_0e47d0ff59d1314b(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0e47d0ff59d1314b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0e47d0ff59d1314b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0E47D0FF59D1314B,
        GROUP_NAME,
        "count_rust_d_delta_php_0e47d0ff59d1314b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0e47d0ff59d1314b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0e47d0ff59d1314b)]
    fn rust_0e47d0ff59d1314b(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0e47d0ff59d1314b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0e47d0ff59d1314b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0E47D0FF59D1314B,
        GROUP_NAME,
        "count_rust_d_delta_php_0e47d0ff59d1314b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0e47d0ff59d1314b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0e47d0ff59d1314b)]
    fn reference_0e47d0ff59d1314b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0e47d0ff59d1314b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0efce6886f0302f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0EFCE6886F0302F7,
        GROUP_NAME,
        "count_pcre_pattern_0efce6886f0302f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0efce6886f0302f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0efce6886f0302f7)]
    fn native_0efce6886f0302f7(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0efce6886f0302f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0efce6886f0302f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0EFCE6886F0302F7,
        GROUP_NAME,
        "count_rust_pattern_0efce6886f0302f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0efce6886f0302f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0efce6886f0302f7)]
    fn rust_0efce6886f0302f7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0efce6886f0302f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0efce6886f0302f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0EFCE6886F0302F7,
        GROUP_NAME,
        "count_rust_pattern_0efce6886f0302f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0efce6886f0302f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0efce6886f0302f7)]
    fn reference_0efce6886f0302f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0efce6886f0302f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b91f66e285c7f24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1B91F66E285C7F24, GROUP_NAME, "count_rust_url_1b91f66e285c7f24")]
    #[bench::empty(args = (0usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b91f66e285c7f24)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b91f66e285c7f24)]
    fn rust_1b91f66e285c7f24(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b91f66e285c7f24"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b91f66e285c7f24(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B91F66E285C7F24,
        GROUP_NAME,
        "count_rust_url_1b91f66e285c7f24"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b91f66e285c7f24)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b91f66e285c7f24)]
    fn reference_1b91f66e285c7f24(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b91f66e285c7f24"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2de65d669ca9eb0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2DE65D669CA9EB0B, GROUP_NAME, "count_pcre_w_2de65d669ca9eb0b")]
    #[bench::empty(args = (0usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2de65d669ca9eb0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2de65d669ca9eb0b)]
    fn native_2de65d669ca9eb0b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2de65d669ca9eb0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2de65d669ca9eb0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2DE65D669CA9EB0B, GROUP_NAME, "count_rust_w_2de65d669ca9eb0b")]
    #[bench::empty(args = (0usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2de65d669ca9eb0b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2de65d669ca9eb0b)]
    fn rust_2de65d669ca9eb0b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2de65d669ca9eb0b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2de65d669ca9eb0b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2DE65D669CA9EB0B,
        GROUP_NAME,
        "count_rust_w_2de65d669ca9eb0b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2de65d669ca9eb0b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2de65d669ca9eb0b)]
    fn reference_2de65d669ca9eb0b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2de65d669ca9eb0b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_369ac28b38616124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_369AC28B38616124, GROUP_NAME, "count_rust_flags_369ac28b38616124")]
    #[bench::empty(args = (0usize), setup = setup_rust_369ac28b38616124)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_369ac28b38616124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_369ac28b38616124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_369ac28b38616124)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_369ac28b38616124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_369ac28b38616124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_369ac28b38616124)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_369ac28b38616124)]
    #[bench::space_run(args = (8usize), setup = setup_rust_369ac28b38616124)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_369ac28b38616124)]
    #[bench::alternating(args = (10usize), setup = setup_rust_369ac28b38616124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_369ac28b38616124)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_369ac28b38616124)]
    fn rust_369ac28b38616124(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_369ac28b38616124"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_369ac28b38616124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_369AC28B38616124,
        GROUP_NAME,
        "count_rust_flags_369ac28b38616124"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_369ac28b38616124)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_369ac28b38616124)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_369ac28b38616124)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_369ac28b38616124)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_369ac28b38616124)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_369ac28b38616124)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_369ac28b38616124)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_369ac28b38616124)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_369ac28b38616124)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_369ac28b38616124)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_369ac28b38616124)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_369ac28b38616124)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_369ac28b38616124)]
    fn reference_369ac28b38616124(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_369ac28b38616124"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b27a58dca807ac3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B27A58DCA807AC3,
        GROUP_NAME,
        "count_rust_undefined_prefix_found_3b27a58dca807ac3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b27a58dca807ac3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b27a58dca807ac3)]
    fn rust_3b27a58dca807ac3(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b27a58dca807ac3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b27a58dca807ac3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B27A58DCA807AC3,
        GROUP_NAME,
        "count_rust_undefined_prefix_found_3b27a58dca807ac3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b27a58dca807ac3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b27a58dca807ac3)]
    fn reference_3b27a58dca807ac3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b27a58dca807ac3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e3a2eabf7cf44ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_3E3A2EABF7CF44BA, GROUP_NAME, "count_pcre_w_3e3a2eabf7cf44ba")]
    #[bench::empty(args = (0usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e3a2eabf7cf44ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e3a2eabf7cf44ba)]
    fn native_3e3a2eabf7cf44ba(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e3a2eabf7cf44ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3e3a2eabf7cf44ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_3E3A2EABF7CF44BA, GROUP_NAME, "count_rust_w_3e3a2eabf7cf44ba")]
    #[bench::empty(args = (0usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3e3a2eabf7cf44ba)]
    fn rust_3e3a2eabf7cf44ba(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3e3a2eabf7cf44ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3e3a2eabf7cf44ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3E3A2EABF7CF44BA,
        GROUP_NAME,
        "count_rust_w_3e3a2eabf7cf44ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3e3a2eabf7cf44ba)]
    fn reference_3e3a2eabf7cf44ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3e3a2eabf7cf44ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4df3e44a0e78466a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DF3E44A0E78466A,
        GROUP_NAME,
        "count_rust_pattern_4df3e44a0e78466a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4df3e44a0e78466a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4df3e44a0e78466a)]
    fn rust_4df3e44a0e78466a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4df3e44a0e78466a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4df3e44a0e78466a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DF3E44A0E78466A,
        GROUP_NAME,
        "count_rust_pattern_4df3e44a0e78466a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4df3e44a0e78466a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4df3e44a0e78466a)]
    fn reference_4df3e44a0e78466a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4df3e44a0e78466a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_511e938eb3c2e2ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_511E938EB3C2E2ED,
        GROUP_NAME,
        "count_rust_using_s_networks_511e938eb3c2e2ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_511e938eb3c2e2ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_511e938eb3c2e2ed)]
    fn rust_511e938eb3c2e2ed(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_511e938eb3c2e2ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_511e938eb3c2e2ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_511E938EB3C2E2ED,
        GROUP_NAME,
        "count_rust_using_s_networks_511e938eb3c2e2ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_511e938eb3c2e2ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_511e938eb3c2e2ed)]
    fn reference_511e938eb3c2e2ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_511e938eb3c2e2ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_583fd89c9b7dc5e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_583FD89C9B7DC5E0,
        GROUP_NAME,
        "count_rust_clone_s_583fd89c9b7dc5e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_583fd89c9b7dc5e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_583fd89c9b7dc5e0)]
    fn rust_583fd89c9b7dc5e0(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_583fd89c9b7dc5e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_583fd89c9b7dc5e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_583FD89C9B7DC5E0,
        GROUP_NAME,
        "count_rust_clone_s_583fd89c9b7dc5e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_583fd89c9b7dc5e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_583fd89c9b7dc5e0)]
    fn reference_583fd89c9b7dc5e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_583fd89c9b7dc5e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5c030fc5985d291e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5C030FC5985D291E,
        GROUP_NAME,
        "count_pcre_pattern_5c030fc5985d291e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::space_run(args = (8usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::alternating(args = (10usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5c030fc5985d291e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5c030fc5985d291e)]
    fn native_5c030fc5985d291e(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5c030fc5985d291e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c030fc5985d291e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C030FC5985D291E,
        GROUP_NAME,
        "count_rust_pattern_5c030fc5985d291e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c030fc5985d291e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c030fc5985d291e)]
    fn rust_5c030fc5985d291e(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c030fc5985d291e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c030fc5985d291e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C030FC5985D291E,
        GROUP_NAME,
        "count_rust_pattern_5c030fc5985d291e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c030fc5985d291e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c030fc5985d291e)]
    fn reference_5c030fc5985d291e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c030fc5985d291e"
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
                criterion::BenchmarkId::new(RUST_5933F32752147CB4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5933f32752147cb4(regime);
                    bencher.iter(|| rust_5933f32752147cb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5933F32752147CB4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5933f32752147cb4(regime);
                    bencher.iter(|| reference_5933f32752147cb4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA57D0F6FC4285A8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca57d0f6fc4285a8(regime);
                    bencher.iter(|| rust_ca57d0f6fc4285a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA57D0F6FC4285A8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca57d0f6fc4285a8(regime);
                    bencher.iter(|| reference_ca57d0f6fc4285a8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF72D68BBF7CBFDB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff72d68bbf7cbfdb(regime);
                    bencher.iter(|| rust_ff72d68bbf7cbfdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF72D68BBF7CBFDB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff72d68bbf7cbfdb(regime);
                    bencher.iter(|| reference_ff72d68bbf7cbfdb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_75EC95C28234034B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_75ec95c28234034b(regime);
                    bencher.iter(|| native_75ec95c28234034b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_75EC95C28234034B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_75ec95c28234034b(regime);
                    bencher.iter(|| rust_75ec95c28234034b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_75EC95C28234034B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_75ec95c28234034b(regime);
                    bencher.iter(|| reference_75ec95c28234034b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0060CF51BAC5ED80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0060cf51bac5ed80(regime);
                    bencher.iter(|| native_0060cf51bac5ed80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0060CF51BAC5ED80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0060cf51bac5ed80(regime);
                    bencher.iter(|| rust_0060cf51bac5ed80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0060CF51BAC5ED80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0060cf51bac5ed80(regime);
                    bencher.iter(|| reference_0060cf51bac5ed80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14319010FC443D59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14319010fc443d59(regime);
                    bencher.iter(|| native_14319010fc443d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_14319010FC443D59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_14319010fc443d59(regime);
                    bencher.iter(|| rust_14319010fc443d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_14319010FC443D59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_14319010fc443d59(regime);
                    bencher.iter(|| reference_14319010fc443d59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C9377DADDB91D80.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c9377daddb91d80(regime);
                    bencher.iter(|| rust_7c9377daddb91d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C9377DADDB91D80.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c9377daddb91d80(regime);
                    bencher.iter(|| reference_7c9377daddb91d80(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_53078D28347A0113.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_53078d28347a0113(regime);
                    bencher.iter(|| rust_53078d28347a0113(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_53078D28347A0113.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_53078d28347a0113(regime);
                    bencher.iter(|| reference_53078d28347a0113(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CFFD52369B14E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cffd52369b14e83(regime);
                    bencher.iter(|| native_0cffd52369b14e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CFFD52369B14E83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cffd52369b14e83(regime);
                    bencher.iter(|| rust_0cffd52369b14e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CFFD52369B14E83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cffd52369b14e83(regime);
                    bencher.iter(|| reference_0cffd52369b14e83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_61801C674106B0DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_61801c674106b0dc(regime);
                    bencher.iter(|| native_61801c674106b0dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61801C674106B0DC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61801c674106b0dc(regime);
                    bencher.iter(|| rust_61801c674106b0dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61801C674106B0DC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61801c674106b0dc(regime);
                    bencher.iter(|| reference_61801c674106b0dc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FFFCDBEEBB82C628.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fffcdbeebb82c628(regime);
                    bencher.iter(|| native_fffcdbeebb82c628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFFCDBEEBB82C628.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fffcdbeebb82c628(regime);
                    bencher.iter(|| rust_fffcdbeebb82c628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFFCDBEEBB82C628.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fffcdbeebb82c628(regime);
                    bencher.iter(|| reference_fffcdbeebb82c628(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_50AD59ED44E9E30C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_50ad59ed44e9e30c(regime);
                    bencher.iter(|| native_50ad59ed44e9e30c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50AD59ED44E9E30C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50ad59ed44e9e30c(regime);
                    bencher.iter(|| rust_50ad59ed44e9e30c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50AD59ED44E9E30C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50ad59ed44e9e30c(regime);
                    bencher.iter(|| reference_50ad59ed44e9e30c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6E7C8465A9DC6C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6e7c8465a9dc6c73(regime);
                    bencher.iter(|| native_6e7c8465a9dc6c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6E7C8465A9DC6C73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6e7c8465a9dc6c73(regime);
                    bencher.iter(|| rust_6e7c8465a9dc6c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6E7C8465A9DC6C73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6e7c8465a9dc6c73(regime);
                    bencher.iter(|| reference_6e7c8465a9dc6c73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DEE23F34A73CBA11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dee23f34a73cba11(regime);
                    bencher.iter(|| native_dee23f34a73cba11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DEE23F34A73CBA11.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dee23f34a73cba11(regime);
                    bencher.iter(|| rust_dee23f34a73cba11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DEE23F34A73CBA11.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dee23f34a73cba11(regime);
                    bencher.iter(|| reference_dee23f34a73cba11(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E1B9E9A52CCB12AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e1b9e9a52ccb12ae(regime);
                    bencher.iter(|| rust_e1b9e9a52ccb12ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E1B9E9A52CCB12AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e1b9e9a52ccb12ae(regime);
                    bencher.iter(|| reference_e1b9e9a52ccb12ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_520B5E1E7605BBF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_520b5e1e7605bbf7(regime);
                    bencher.iter(|| native_520b5e1e7605bbf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_520B5E1E7605BBF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_520b5e1e7605bbf7(regime);
                    bencher.iter(|| rust_520b5e1e7605bbf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_520B5E1E7605BBF7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_520b5e1e7605bbf7(regime);
                    bencher.iter(|| reference_520b5e1e7605bbf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C92DF1F79AEFAE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c92df1f79aefae8(regime);
                    bencher.iter(|| native_7c92df1f79aefae8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C92DF1F79AEFAE8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c92df1f79aefae8(regime);
                    bencher.iter(|| rust_7c92df1f79aefae8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C92DF1F79AEFAE8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c92df1f79aefae8(regime);
                    bencher.iter(|| reference_7c92df1f79aefae8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0227124CE7198F6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0227124ce7198f6d(regime);
                    bencher.iter(|| native_0227124ce7198f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0227124CE7198F6D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0227124ce7198f6d(regime);
                    bencher.iter(|| rust_0227124ce7198f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0227124CE7198F6D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0227124ce7198f6d(regime);
                    bencher.iter(|| reference_0227124ce7198f6d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_059A4E78645F30AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_059a4e78645f30ae(regime);
                    bencher.iter(|| rust_059a4e78645f30ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_059A4E78645F30AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_059a4e78645f30ae(regime);
                    bencher.iter(|| reference_059a4e78645f30ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_08E87B845CD357F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_08e87b845cd357f4(regime);
                    bencher.iter(|| native_08e87b845cd357f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08E87B845CD357F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08e87b845cd357f4(regime);
                    bencher.iter(|| rust_08e87b845cd357f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08E87B845CD357F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08e87b845cd357f4(regime);
                    bencher.iter(|| reference_08e87b845cd357f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09A2F058D0A6CC6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09a2f058d0a6cc6f(regime);
                    bencher.iter(|| rust_09a2f058d0a6cc6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09A2F058D0A6CC6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09a2f058d0a6cc6f(regime);
                    bencher.iter(|| reference_09a2f058d0a6cc6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0E47D0FF59D1314B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0e47d0ff59d1314b(regime);
                    bencher.iter(|| native_0e47d0ff59d1314b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0E47D0FF59D1314B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0e47d0ff59d1314b(regime);
                    bencher.iter(|| rust_0e47d0ff59d1314b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0E47D0FF59D1314B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0e47d0ff59d1314b(regime);
                    bencher.iter(|| reference_0e47d0ff59d1314b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0EFCE6886F0302F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0efce6886f0302f7(regime);
                    bencher.iter(|| native_0efce6886f0302f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0EFCE6886F0302F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0efce6886f0302f7(regime);
                    bencher.iter(|| rust_0efce6886f0302f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0EFCE6886F0302F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0efce6886f0302f7(regime);
                    bencher.iter(|| reference_0efce6886f0302f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B91F66E285C7F24.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b91f66e285c7f24(regime);
                    bencher.iter(|| rust_1b91f66e285c7f24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B91F66E285C7F24.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b91f66e285c7f24(regime);
                    bencher.iter(|| reference_1b91f66e285c7f24(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2DE65D669CA9EB0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2de65d669ca9eb0b(regime);
                    bencher.iter(|| native_2de65d669ca9eb0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2DE65D669CA9EB0B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2de65d669ca9eb0b(regime);
                    bencher.iter(|| rust_2de65d669ca9eb0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2DE65D669CA9EB0B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2de65d669ca9eb0b(regime);
                    bencher.iter(|| reference_2de65d669ca9eb0b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_369AC28B38616124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_369ac28b38616124(regime);
                    bencher.iter(|| rust_369ac28b38616124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_369AC28B38616124.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_369ac28b38616124(regime);
                    bencher.iter(|| reference_369ac28b38616124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B27A58DCA807AC3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b27a58dca807ac3(regime);
                    bencher.iter(|| rust_3b27a58dca807ac3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B27A58DCA807AC3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b27a58dca807ac3(regime);
                    bencher.iter(|| reference_3b27a58dca807ac3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E3A2EABF7CF44BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e3a2eabf7cf44ba(regime);
                    bencher.iter(|| native_3e3a2eabf7cf44ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3E3A2EABF7CF44BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3e3a2eabf7cf44ba(regime);
                    bencher.iter(|| rust_3e3a2eabf7cf44ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3E3A2EABF7CF44BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3e3a2eabf7cf44ba(regime);
                    bencher.iter(|| reference_3e3a2eabf7cf44ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DF3E44A0E78466A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4df3e44a0e78466a(regime);
                    bencher.iter(|| rust_4df3e44a0e78466a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DF3E44A0E78466A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4df3e44a0e78466a(regime);
                    bencher.iter(|| reference_4df3e44a0e78466a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_511E938EB3C2E2ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_511e938eb3c2e2ed(regime);
                    bencher.iter(|| rust_511e938eb3c2e2ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_511E938EB3C2E2ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_511e938eb3c2e2ed(regime);
                    bencher.iter(|| reference_511e938eb3c2e2ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_583FD89C9B7DC5E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_583fd89c9b7dc5e0(regime);
                    bencher.iter(|| rust_583fd89c9b7dc5e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_583FD89C9B7DC5E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_583fd89c9b7dc5e0(regime);
                    bencher.iter(|| reference_583fd89c9b7dc5e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5C030FC5985D291E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5c030fc5985d291e(regime);
                    bencher.iter(|| native_5c030fc5985d291e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C030FC5985D291E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c030fc5985d291e(regime);
                    bencher.iter(|| rust_5c030fc5985d291e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C030FC5985D291E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c030fc5985d291e(regime);
                    bencher.iter(|| reference_5c030fc5985d291e(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_5933F32752147CB4 , REFERENCE_5933F32752147CB4 , RUST_CA57D0F6FC4285A8 , REFERENCE_CA57D0F6FC4285A8 , RUST_FF72D68BBF7CBFDB , REFERENCE_FF72D68BBF7CBFDB , NATIVE_75EC95C28234034B , RUST_75EC95C28234034B , REFERENCE_75EC95C28234034B , NATIVE_0060CF51BAC5ED80 , RUST_0060CF51BAC5ED80 , REFERENCE_0060CF51BAC5ED80 , NATIVE_14319010FC443D59 , RUST_14319010FC443D59 , REFERENCE_14319010FC443D59 , RUST_7C9377DADDB91D80 , REFERENCE_7C9377DADDB91D80 , RUST_53078D28347A0113 , REFERENCE_53078D28347A0113 , NATIVE_0CFFD52369B14E83 , RUST_0CFFD52369B14E83 , REFERENCE_0CFFD52369B14E83 , NATIVE_61801C674106B0DC , RUST_61801C674106B0DC , REFERENCE_61801C674106B0DC , NATIVE_FFFCDBEEBB82C628 , RUST_FFFCDBEEBB82C628 , REFERENCE_FFFCDBEEBB82C628 , NATIVE_50AD59ED44E9E30C , RUST_50AD59ED44E9E30C , REFERENCE_50AD59ED44E9E30C , NATIVE_6E7C8465A9DC6C73 , RUST_6E7C8465A9DC6C73 , REFERENCE_6E7C8465A9DC6C73 , NATIVE_DEE23F34A73CBA11 , RUST_DEE23F34A73CBA11 , REFERENCE_DEE23F34A73CBA11 , RUST_E1B9E9A52CCB12AE , REFERENCE_E1B9E9A52CCB12AE , NATIVE_520B5E1E7605BBF7 , RUST_520B5E1E7605BBF7 , REFERENCE_520B5E1E7605BBF7 , NATIVE_7C92DF1F79AEFAE8 , RUST_7C92DF1F79AEFAE8 , REFERENCE_7C92DF1F79AEFAE8 , NATIVE_0227124CE7198F6D , RUST_0227124CE7198F6D , REFERENCE_0227124CE7198F6D , RUST_059A4E78645F30AE , REFERENCE_059A4E78645F30AE , NATIVE_08E87B845CD357F4 , RUST_08E87B845CD357F4 , REFERENCE_08E87B845CD357F4 , RUST_09A2F058D0A6CC6F , REFERENCE_09A2F058D0A6CC6F , NATIVE_0E47D0FF59D1314B , RUST_0E47D0FF59D1314B , REFERENCE_0E47D0FF59D1314B , NATIVE_0EFCE6886F0302F7 , RUST_0EFCE6886F0302F7 , REFERENCE_0EFCE6886F0302F7 , RUST_1B91F66E285C7F24 , REFERENCE_1B91F66E285C7F24 , NATIVE_2DE65D669CA9EB0B , RUST_2DE65D669CA9EB0B , REFERENCE_2DE65D669CA9EB0B , RUST_369AC28B38616124 , REFERENCE_369AC28B38616124 , RUST_3B27A58DCA807AC3 , REFERENCE_3B27A58DCA807AC3 , NATIVE_3E3A2EABF7CF44BA , RUST_3E3A2EABF7CF44BA , REFERENCE_3E3A2EABF7CF44BA , RUST_4DF3E44A0E78466A , REFERENCE_4DF3E44A0E78466A , RUST_511E938EB3C2E2ED , REFERENCE_511E938EB3C2E2ED , RUST_583FD89C9B7DC5E0 , REFERENCE_583FD89C9B7DC5E0 , NATIVE_5C030FC5985D291E , RUST_5C030FC5985D291E , REFERENCE_5C030FC5985D291E] , } , } ,);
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
