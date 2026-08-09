//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_002";
regexity::regex!(Native0, "(?<package_name>.+?)-\\d+", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "(?<package_name>.+?)-\\d+", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "([a-zA-Z]+)[_-]([a-zA-Z]{2})\\s", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "([a-zA-Z]+)[_-]([a-zA-Z]{2})\\s", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "([A-Za-z ]+)\\s+(\\d+)\\.\\d{8}[.\\d]*",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "([A-Za-z ]+)\\s+(\\d+)\\.\\d{8}[.\\d]*",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "([0-9.]+)\\sms\\s+.*\\n.*\\n.*:\\s+([0-9.]+)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "([0-9.]+)\\sms\\s+.*\\n.*\\n.*:\\s+([0-9.]+)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "([A-Z\\d]+)([A-Z][a-z])", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "([A-Z\\d]+)([A-Z][a-z])", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "(\\d+)([hms])", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "(\\d+)([hms])", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "(\\S+)[\\/\\_](\\d+)\\-(\\d+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "(\\S+)[\\/\\_](\\d+)\\-(\\d+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "(\\S+)\\s+(\\S+)\\s+(\\S+)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "(\\S+)\\s+(\\S+)\\s+(\\S+)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "(\\d+)\\s+(\\w+)\\s+(\\d+)\\s+(\\S+)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "(\\d+)\\s+(\\w+)\\s+(\\d+)\\s+(\\S+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+\\S+\\s+(.+)\\s",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+\\S+\\s+(.+)\\s",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "(\\S+)\\s+(\\d+)\\s*pos.\\s+(\\d*)\\s*-\\s+(\\d*)\\s*\\[\\s+(\\d*),\\s+(\\S*)\\]\\s*(\\w+)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "(\\S+)\\s+(\\d+)\\s*pos.\\s+(\\d*)\\s*-\\s+(\\d*)\\s*\\[\\s+(\\d*),\\s+(\\S*)\\]\\s*(\\w+)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "(\\S+)\\s+-([^#]+?)\\s", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "(\\S+)\\s+-([^#]+?)\\s", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "(\\S+)\\s+\\((\\d+)x\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "(\\S+)\\s+\\((\\d+)x\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "(\\S+)\\s+:\\s+\\[(\\d+)\\],.+bytes,\\s+([0-9\\.]+)\\s+ms\\s+\\(",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "(\\S+)\\s+:\\s+\\[(\\d+)\\],.+bytes,\\s+([0-9\\.]+)\\s+ms\\s+\\(",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "(\\d+)\\s+rows;\\s*(\\d+)\\s+columns;",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "(\\d+)\\s+rows;\\s*(\\d+)\\s+columns;",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "(\\S+)\\s+\\(>?(\\S+)\\s", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "(\\S+)\\s+\\(>?(\\S+)\\s", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "(?<keyword>\\S+).*#", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "(?<keyword>\\S+).*#", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "(\\w+)\\s*::\\s*(\\w+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "(\\w+)\\s*::\\s*(\\w+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "(\\S+)\\,(\\d+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "(\\S+)\\,(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?P<locale>[^/]+)/Plugins/(?P<plugin>[^/]+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?P<locale>[^/]+)/Plugins/(?P<plugin>[^/]+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "(.+)\\=\\*(.+)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "(.+)\\=\\*(.+)", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "(\\d+)\\-(\\d+)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "(\\d+)\\-(\\d+)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "(\\S+)/(\\d+)-(\\d+)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "(\\S+)/(\\d+)-(\\d+)", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(\\S+)\\/(\\d+)-(\\d+)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(\\S+)\\/(\\d+)-(\\d+)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "(\\S+)\\((.+)\\)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "(\\S+)\\((.+)\\)", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "([\\w\\-]+)\\((\\d+)\\)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "([\\w\\-]+)\\((\\d+)\\)", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "([^<]+)<([^>]+)>", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "([^<]+)<([^>]+)>", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "(\\d+)\\.(\\d{3})(\\d{3})", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "(\\d+)\\.(\\d{3})(\\d{3})", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "([^=]+)=(.*)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "([^=]+)=(.*)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "([\\w_]+)\\.po", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "([\\w_]+)\\.po", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "(?<feature_flag>\\d+)/edit", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "(?<feature_flag>\\d+)/edit", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "([^\\/]+)\\/lang", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "([^\\/]+)\\/lang", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 1351usize,
        id: "8294c2ffe2eaa45b",
        pattern: "(?<package_name>.+?)-\\d+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/hackage.rb",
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
        index: 2554usize,
        id: "4275d45baeedc0a3",
        pattern: "([a-zA-Z]+)[_-]([a-zA-Z]{2})\\s",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/Heuristic.pm",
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
        index: 2372usize,
        id: "ad27923f9bb4025d",
        pattern: "([A-Za-z ]+)\\s+(\\d+)\\.\\d{8}[.\\d]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 2316usize,
        id: "f31b9f334d300450",
        pattern: "([0-9.]+)\\sms\\s+.*\\n.*\\n.*:\\s+([0-9.]+)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/NFSping.pm",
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
        index: 2358usize,
        id: "038f3d1ef0ea69e0",
        pattern: "([A-Z\\d]+)([A-Z][a-z])",
        engine: "Ruby Onigmo",
        url: "https://github.com/github-linguist/linguist/blob/8c837ad4158385a01d394238e185592f6687ac20/samples/Ruby/inflector.rb",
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
        index: 2730usize,
        id: "839c202502cbc738",
        pattern: "(\\d+)([hms])",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/youtube_tag.rb",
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
        index: 2657usize,
        id: "09db3c65a0b8c7df",
        pattern: "(\\S+)[\\/\\_](\\d+)\\-(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_search2alnblocks",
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
        index: 2664usize,
        id: "1783ce66f77f8ea2",
        pattern: "(\\S+)\\s+(\\S+)\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/phd.pm",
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
        index: 2755usize,
        id: "f3517d4b98d19945",
        pattern: "(\\d+)\\s+(\\w+)\\s+(\\d+)\\s+(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
        index: 2417usize,
        id: "fe8b2af4bc66cbba",
        pattern: "([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+([\\d\\.]+)\\s+\\S+\\s+(.+)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/score-ranges-from-freqs",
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
        index: 2665usize,
        id: "bada9a71aa6adacb",
        pattern: "(\\S+)\\s+(\\d+)\\s*pos.\\s+(\\d*)\\s*-\\s+(\\d*)\\s*\\[\\s+(\\d*),\\s+(\\S*)\\]\\s*(\\w+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Profile.pm",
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
        index: 2667usize,
        id: "7bcc9de4797083b4",
        pattern: "(\\S+)\\s+-([^#]+?)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/os2/perl2cmd.pl",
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
        index: 2670usize,
        id: "35e78242f2f9be03",
        pattern: "(\\S+)\\s+\\((\\d+)x\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/View/Themed/Overmind/Users/view_login_history.ctp",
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
        index: 2669usize,
        id: "7f64e93e2b285c8e",
        pattern: "(\\S+)\\s+:\\s+\\[(\\d+)\\],.+bytes,\\s+([0-9\\.]+)\\s+ms\\s+\\(",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/FPingContinuous.pm",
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
        index: 2756usize,
        id: "afbdf4c342c88c8e",
        pattern: "(\\d+)\\s+rows;\\s*(\\d+)\\s+columns;",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseConsole.php",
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
        index: 2671usize,
        id: "e5d85113b63fc979",
        pattern: "(\\S+)\\s+\\(>?(\\S+)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/sim4.pm",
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
        index: 1337usize,
        id: "c60fee20ee4672cf",
        pattern: "(?<keyword>\\S+).*#",
        engine: "Ruby Onigmo",
        url: "https://github.com/rubocop/rubocop/blob/503d95b7ae5b714a01c58e542194ec6f3be03213/lib/rubocop/cop/style/commented_keyword.rb",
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
        index: 2864usize,
        id: "c2c1af96cb90bef1",
        pattern: "(\\w+)\\s*::\\s*(\\w+)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Controller/BenchmarksController.php",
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
        index: 2659usize,
        id: "06cb038f74de6742",
        pattern: "(\\S+)\\,(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_fetch",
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
        index: 1400usize,
        id: "2d2d81ba55c23bf4",
        pattern: "(?P<locale>[^/]+)/Plugins/(?P<plugin>[^/]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/System/Snippet/Service/TranslationLoader.php",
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
        index: 710usize,
        id: "7f71e924673ecf98",
        pattern: "(.+)\\=\\*(.+)",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Console/Parser.php",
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
        index: 2741usize,
        id: "bb801af0897b5364",
        pattern: "(\\d+)\\-(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/tigrxml.pm",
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
        index: 2654usize,
        id: "cfb34cdc12445e1c",
        pattern: "(\\S+)/(\\d+)-(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/msf.pm",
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
        index: 2662usize,
        id: "ea269aa4c4f5c774",
        pattern: "(\\S+)\\/(\\d+)-(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/po.pm",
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
        index: 2658usize,
        id: "0dd3a8422249e23b",
        pattern: "(\\S+)\\((.+)\\)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
        index: 2445usize,
        id: "65097d08e8690c50",
        pattern: "([\\w\\-]+)\\((\\d+)\\)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/SNMP_util.pm",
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
        index: 2497usize,
        id: "9a8649c483c871dd",
        pattern: "([^<]+)<([^>]+)>",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Common/Index/Mirror.pm",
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
        index: 2747usize,
        id: "e462cb12217e4195",
        pattern: "(\\d+)\\.(\\d{3})(\\d{3})",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
        index: 2500usize,
        id: "ec2357d2920aae8c",
        pattern: "([^=]+)=(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Editor.pm",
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
        index: 2451usize,
        id: "73e179c4f9258de6",
        pattern: "([\\w_]+)\\.po",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/rt-message-catalog",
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
        index: 1322usize,
        id: "915f7b839f8e9fee",
        pattern: "(?<feature_flag>\\d+)/edit",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/app/models/operations/feature_flag.rb",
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
        index: 2510usize,
        id: "d0f3f699658fdceb",
        pattern: "([^\\/]+)\\/lang",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/LanguagesManager/API.php",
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
    fn setup_native_8294c2ffe2eaa45b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8294C2FFE2EAA45B,
        GROUP_NAME,
        "count_pcre_package_name_d_8294c2ffe2eaa45b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::space_run(args = (8usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::alternating(args = (10usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8294c2ffe2eaa45b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8294c2ffe2eaa45b)]
    fn native_8294c2ffe2eaa45b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8294c2ffe2eaa45b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8294c2ffe2eaa45b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8294C2FFE2EAA45B,
        GROUP_NAME,
        "count_rust_package_name_d_8294c2ffe2eaa45b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8294c2ffe2eaa45b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8294c2ffe2eaa45b)]
    fn rust_8294c2ffe2eaa45b(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8294c2ffe2eaa45b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8294c2ffe2eaa45b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8294C2FFE2EAA45B,
        GROUP_NAME,
        "count_rust_package_name_d_8294c2ffe2eaa45b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8294c2ffe2eaa45b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8294c2ffe2eaa45b)]
    fn reference_8294c2ffe2eaa45b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8294c2ffe2eaa45b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4275d45baeedc0a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4275D45BAEEDC0A3,
        GROUP_NAME,
        "count_pcre_a_za_z_a_4275d45baeedc0a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::space_run(args = (8usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::alternating(args = (10usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4275d45baeedc0a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4275d45baeedc0a3)]
    fn native_4275d45baeedc0a3(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4275d45baeedc0a3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4275d45baeedc0a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4275D45BAEEDC0A3,
        GROUP_NAME,
        "count_rust_a_za_z_a_4275d45baeedc0a3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4275d45baeedc0a3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4275d45baeedc0a3)]
    fn rust_4275d45baeedc0a3(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4275d45baeedc0a3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4275d45baeedc0a3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4275D45BAEEDC0A3,
        GROUP_NAME,
        "count_rust_a_za_z_a_4275d45baeedc0a3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4275d45baeedc0a3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4275d45baeedc0a3)]
    fn reference_4275d45baeedc0a3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4275d45baeedc0a3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ad27923f9bb4025d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AD27923F9BB4025D,
        GROUP_NAME,
        "count_pcre_a_za_z_s_ad27923f9bb4025d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad27923f9bb4025d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad27923f9bb4025d)]
    fn native_ad27923f9bb4025d(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad27923f9bb4025d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad27923f9bb4025d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD27923F9BB4025D,
        GROUP_NAME,
        "count_rust_a_za_z_s_ad27923f9bb4025d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad27923f9bb4025d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad27923f9bb4025d)]
    fn rust_ad27923f9bb4025d(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad27923f9bb4025d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad27923f9bb4025d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD27923F9BB4025D,
        GROUP_NAME,
        "count_rust_a_za_z_s_ad27923f9bb4025d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad27923f9bb4025d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad27923f9bb4025d)]
    fn reference_ad27923f9bb4025d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad27923f9bb4025d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f31b9f334d300450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F31B9F334D300450,
        GROUP_NAME,
        "count_pcre_0_9_sms_s_f31b9f334d300450"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f31b9f334d300450)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f31b9f334d300450)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f31b9f334d300450)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f31b9f334d300450)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f31b9f334d300450)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f31b9f334d300450)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f31b9f334d300450)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f31b9f334d300450)]
    #[bench::space_run(args = (8usize), setup = setup_native_f31b9f334d300450)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f31b9f334d300450)]
    #[bench::alternating(args = (10usize), setup = setup_native_f31b9f334d300450)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f31b9f334d300450)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f31b9f334d300450)]
    fn native_f31b9f334d300450(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f31b9f334d300450"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f31b9f334d300450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F31B9F334D300450,
        GROUP_NAME,
        "count_rust_0_9_sms_s_f31b9f334d300450"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f31b9f334d300450)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f31b9f334d300450)]
    fn rust_f31b9f334d300450(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f31b9f334d300450"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f31b9f334d300450(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F31B9F334D300450,
        GROUP_NAME,
        "count_rust_0_9_sms_s_f31b9f334d300450"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f31b9f334d300450)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f31b9f334d300450)]
    fn reference_f31b9f334d300450(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f31b9f334d300450"
        );
        std::hint::black_box(result)
    }
    fn setup_native_038f3d1ef0ea69e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_038F3D1EF0EA69E0,
        GROUP_NAME,
        "count_pcre_a_z_d_a_038f3d1ef0ea69e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_038f3d1ef0ea69e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_038f3d1ef0ea69e0)]
    fn native_038f3d1ef0ea69e0(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_038f3d1ef0ea69e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_038f3d1ef0ea69e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_038F3D1EF0EA69E0,
        GROUP_NAME,
        "count_rust_a_z_d_a_038f3d1ef0ea69e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_038f3d1ef0ea69e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_038f3d1ef0ea69e0)]
    fn rust_038f3d1ef0ea69e0(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_038f3d1ef0ea69e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_038f3d1ef0ea69e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_038F3D1EF0EA69E0,
        GROUP_NAME,
        "count_rust_a_z_d_a_038f3d1ef0ea69e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_038f3d1ef0ea69e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_038f3d1ef0ea69e0)]
    fn reference_038f3d1ef0ea69e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_038f3d1ef0ea69e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_839c202502cbc738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_839C202502CBC738,
        GROUP_NAME,
        "count_pcre_d_hms_839c202502cbc738"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_839c202502cbc738)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_839c202502cbc738)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_839c202502cbc738)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_839c202502cbc738)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_839c202502cbc738)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_839c202502cbc738)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_839c202502cbc738)]
    #[bench::zero_run(args = (7usize), setup = setup_native_839c202502cbc738)]
    #[bench::space_run(args = (8usize), setup = setup_native_839c202502cbc738)]
    #[bench::newline_run(args = (9usize), setup = setup_native_839c202502cbc738)]
    #[bench::alternating(args = (10usize), setup = setup_native_839c202502cbc738)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_839c202502cbc738)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_839c202502cbc738)]
    fn native_839c202502cbc738(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_839c202502cbc738"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_839c202502cbc738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_839C202502CBC738, GROUP_NAME, "count_rust_d_hms_839c202502cbc738")]
    #[bench::empty(args = (0usize), setup = setup_rust_839c202502cbc738)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_839c202502cbc738)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_839c202502cbc738)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_839c202502cbc738)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_839c202502cbc738)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_839c202502cbc738)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_839c202502cbc738)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_839c202502cbc738)]
    #[bench::space_run(args = (8usize), setup = setup_rust_839c202502cbc738)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_839c202502cbc738)]
    #[bench::alternating(args = (10usize), setup = setup_rust_839c202502cbc738)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_839c202502cbc738)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_839c202502cbc738)]
    fn rust_839c202502cbc738(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_839c202502cbc738"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_839c202502cbc738(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_839C202502CBC738,
        GROUP_NAME,
        "count_rust_d_hms_839c202502cbc738"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_839c202502cbc738)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_839c202502cbc738)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_839c202502cbc738)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_839c202502cbc738)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_839c202502cbc738)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_839c202502cbc738)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_839c202502cbc738)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_839c202502cbc738)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_839c202502cbc738)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_839c202502cbc738)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_839c202502cbc738)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_839c202502cbc738)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_839c202502cbc738)]
    fn reference_839c202502cbc738(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_839c202502cbc738"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09db3c65a0b8c7df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09DB3C65A0B8C7DF,
        GROUP_NAME,
        "count_pcre_s_d_d_09db3c65a0b8c7df"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::space_run(args = (8usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::alternating(args = (10usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09db3c65a0b8c7df)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09db3c65a0b8c7df)]
    fn native_09db3c65a0b8c7df(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09db3c65a0b8c7df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_09db3c65a0b8c7df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_09DB3C65A0B8C7DF, GROUP_NAME, "count_rust_s_d_d_09db3c65a0b8c7df")]
    #[bench::empty(args = (0usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_09db3c65a0b8c7df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_09db3c65a0b8c7df)]
    fn rust_09db3c65a0b8c7df(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_09db3c65a0b8c7df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_09db3c65a0b8c7df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_09DB3C65A0B8C7DF,
        GROUP_NAME,
        "count_rust_s_d_d_09db3c65a0b8c7df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_09db3c65a0b8c7df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_09db3c65a0b8c7df)]
    fn reference_09db3c65a0b8c7df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_09db3c65a0b8c7df"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1783ce66f77f8ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1783CE66F77F8EA2,
        GROUP_NAME,
        "count_pcre_s_s_s_s_1783ce66f77f8ea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::space_run(args = (8usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::alternating(args = (10usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1783ce66f77f8ea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1783ce66f77f8ea2)]
    fn native_1783ce66f77f8ea2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1783ce66f77f8ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1783ce66f77f8ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1783CE66F77F8EA2,
        GROUP_NAME,
        "count_rust_s_s_s_s_1783ce66f77f8ea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1783ce66f77f8ea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1783ce66f77f8ea2)]
    fn rust_1783ce66f77f8ea2(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1783ce66f77f8ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1783ce66f77f8ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1783CE66F77F8EA2,
        GROUP_NAME,
        "count_rust_s_s_s_s_1783ce66f77f8ea2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1783ce66f77f8ea2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1783ce66f77f8ea2)]
    fn reference_1783ce66f77f8ea2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1783ce66f77f8ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3517d4b98d19945(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3517D4B98D19945,
        GROUP_NAME,
        "count_pcre_d_s_w_s_f3517d4b98d19945"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3517d4b98d19945)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3517d4b98d19945)]
    fn native_f3517d4b98d19945(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3517d4b98d19945"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3517d4b98d19945(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F3517D4B98D19945,
        GROUP_NAME,
        "count_rust_d_s_w_s_f3517d4b98d19945"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3517d4b98d19945)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3517d4b98d19945)]
    fn rust_f3517d4b98d19945(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3517d4b98d19945"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3517d4b98d19945(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3517D4B98D19945,
        GROUP_NAME,
        "count_rust_d_s_w_s_f3517d4b98d19945"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3517d4b98d19945)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3517d4b98d19945)]
    fn reference_f3517d4b98d19945(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3517d4b98d19945"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe8b2af4bc66cbba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE8B2AF4BC66CBBA,
        GROUP_NAME,
        "count_pcre_d_s_d_s_fe8b2af4bc66cbba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe8b2af4bc66cbba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe8b2af4bc66cbba)]
    fn native_fe8b2af4bc66cbba(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe8b2af4bc66cbba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe8b2af4bc66cbba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE8B2AF4BC66CBBA,
        GROUP_NAME,
        "count_rust_d_s_d_s_fe8b2af4bc66cbba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe8b2af4bc66cbba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe8b2af4bc66cbba)]
    fn rust_fe8b2af4bc66cbba(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe8b2af4bc66cbba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe8b2af4bc66cbba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE8B2AF4BC66CBBA,
        GROUP_NAME,
        "count_rust_d_s_d_s_fe8b2af4bc66cbba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe8b2af4bc66cbba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe8b2af4bc66cbba)]
    fn reference_fe8b2af4bc66cbba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe8b2af4bc66cbba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bada9a71aa6adacb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BADA9A71AA6ADACB,
        GROUP_NAME,
        "count_pcre_s_s_d_s_bada9a71aa6adacb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::space_run(args = (8usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::alternating(args = (10usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bada9a71aa6adacb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bada9a71aa6adacb)]
    fn native_bada9a71aa6adacb(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bada9a71aa6adacb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bada9a71aa6adacb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BADA9A71AA6ADACB,
        GROUP_NAME,
        "count_rust_s_s_d_s_bada9a71aa6adacb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bada9a71aa6adacb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bada9a71aa6adacb)]
    fn rust_bada9a71aa6adacb(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bada9a71aa6adacb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bada9a71aa6adacb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BADA9A71AA6ADACB,
        GROUP_NAME,
        "count_rust_s_s_d_s_bada9a71aa6adacb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bada9a71aa6adacb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bada9a71aa6adacb)]
    fn reference_bada9a71aa6adacb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bada9a71aa6adacb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7bcc9de4797083b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7BCC9DE4797083B4,
        GROUP_NAME,
        "count_pcre_s_s_s_7bcc9de4797083b4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::space_run(args = (8usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::alternating(args = (10usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7bcc9de4797083b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7bcc9de4797083b4)]
    fn native_7bcc9de4797083b4(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7bcc9de4797083b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7bcc9de4797083b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7BCC9DE4797083B4, GROUP_NAME, "count_rust_s_s_s_7bcc9de4797083b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7bcc9de4797083b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7bcc9de4797083b4)]
    fn rust_7bcc9de4797083b4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7bcc9de4797083b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7bcc9de4797083b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7BCC9DE4797083B4,
        GROUP_NAME,
        "count_rust_s_s_s_7bcc9de4797083b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7bcc9de4797083b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7bcc9de4797083b4)]
    fn reference_7bcc9de4797083b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7bcc9de4797083b4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35e78242f2f9be03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35E78242F2F9BE03,
        GROUP_NAME,
        "count_pcre_s_s_d_x_35e78242f2f9be03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::space_run(args = (8usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::alternating(args = (10usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35e78242f2f9be03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35e78242f2f9be03)]
    fn native_35e78242f2f9be03(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35e78242f2f9be03"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35e78242f2f9be03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35E78242F2F9BE03,
        GROUP_NAME,
        "count_rust_s_s_d_x_35e78242f2f9be03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35e78242f2f9be03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35e78242f2f9be03)]
    fn rust_35e78242f2f9be03(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35e78242f2f9be03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35e78242f2f9be03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35E78242F2F9BE03,
        GROUP_NAME,
        "count_rust_s_s_d_x_35e78242f2f9be03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35e78242f2f9be03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35e78242f2f9be03)]
    fn reference_35e78242f2f9be03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35e78242f2f9be03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f64e93e2b285c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F64E93E2B285C8E,
        GROUP_NAME,
        "count_pcre_s_s_s_d_7f64e93e2b285c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f64e93e2b285c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f64e93e2b285c8e)]
    fn native_7f64e93e2b285c8e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f64e93e2b285c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f64e93e2b285c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F64E93E2B285C8E,
        GROUP_NAME,
        "count_rust_s_s_s_d_7f64e93e2b285c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f64e93e2b285c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f64e93e2b285c8e)]
    fn rust_7f64e93e2b285c8e(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f64e93e2b285c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f64e93e2b285c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F64E93E2B285C8E,
        GROUP_NAME,
        "count_rust_s_s_s_d_7f64e93e2b285c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f64e93e2b285c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f64e93e2b285c8e)]
    fn reference_7f64e93e2b285c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f64e93e2b285c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_afbdf4c342c88c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AFBDF4C342C88C8E,
        GROUP_NAME,
        "count_pcre_d_s_rows_s_afbdf4c342c88c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_afbdf4c342c88c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_afbdf4c342c88c8e)]
    fn native_afbdf4c342c88c8e(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_afbdf4c342c88c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_afbdf4c342c88c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AFBDF4C342C88C8E,
        GROUP_NAME,
        "count_rust_d_s_rows_s_afbdf4c342c88c8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_afbdf4c342c88c8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_afbdf4c342c88c8e)]
    fn rust_afbdf4c342c88c8e(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_afbdf4c342c88c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_afbdf4c342c88c8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AFBDF4C342C88C8E,
        GROUP_NAME,
        "count_rust_d_s_rows_s_afbdf4c342c88c8e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_afbdf4c342c88c8e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_afbdf4c342c88c8e)]
    fn reference_afbdf4c342c88c8e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_afbdf4c342c88c8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e5d85113b63fc979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E5D85113B63FC979,
        GROUP_NAME,
        "count_pcre_s_s_s_s_e5d85113b63fc979"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::space_run(args = (8usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::alternating(args = (10usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e5d85113b63fc979)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e5d85113b63fc979)]
    fn native_e5d85113b63fc979(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e5d85113b63fc979"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5d85113b63fc979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5D85113B63FC979,
        GROUP_NAME,
        "count_rust_s_s_s_s_e5d85113b63fc979"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5d85113b63fc979)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5d85113b63fc979)]
    fn rust_e5d85113b63fc979(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5d85113b63fc979"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5d85113b63fc979(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5D85113B63FC979,
        GROUP_NAME,
        "count_rust_s_s_s_s_e5d85113b63fc979"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5d85113b63fc979)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5d85113b63fc979)]
    fn reference_e5d85113b63fc979(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5d85113b63fc979"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c60fee20ee4672cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C60FEE20EE4672CF,
        GROUP_NAME,
        "count_pcre_keyword_s_c60fee20ee4672cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c60fee20ee4672cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c60fee20ee4672cf)]
    fn native_c60fee20ee4672cf(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c60fee20ee4672cf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c60fee20ee4672cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C60FEE20EE4672CF,
        GROUP_NAME,
        "count_rust_keyword_s_c60fee20ee4672cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c60fee20ee4672cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c60fee20ee4672cf)]
    fn rust_c60fee20ee4672cf(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c60fee20ee4672cf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c60fee20ee4672cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C60FEE20EE4672CF,
        GROUP_NAME,
        "count_rust_keyword_s_c60fee20ee4672cf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c60fee20ee4672cf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c60fee20ee4672cf)]
    fn reference_c60fee20ee4672cf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c60fee20ee4672cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c2c1af96cb90bef1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C2C1AF96CB90BEF1,
        GROUP_NAME,
        "count_pcre_w_s_s_w_c2c1af96cb90bef1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::space_run(args = (8usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::alternating(args = (10usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c2c1af96cb90bef1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c2c1af96cb90bef1)]
    fn native_c2c1af96cb90bef1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c2c1af96cb90bef1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c2c1af96cb90bef1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C2C1AF96CB90BEF1,
        GROUP_NAME,
        "count_rust_w_s_s_w_c2c1af96cb90bef1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c2c1af96cb90bef1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c2c1af96cb90bef1)]
    fn rust_c2c1af96cb90bef1(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c2c1af96cb90bef1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c2c1af96cb90bef1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C2C1AF96CB90BEF1,
        GROUP_NAME,
        "count_rust_w_s_s_w_c2c1af96cb90bef1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c2c1af96cb90bef1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c2c1af96cb90bef1)]
    fn reference_c2c1af96cb90bef1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c2c1af96cb90bef1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_06cb038f74de6742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_06CB038F74DE6742, GROUP_NAME, "count_pcre_s_d_06cb038f74de6742")]
    #[bench::empty(args = (0usize), setup = setup_native_06cb038f74de6742)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_06cb038f74de6742)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_06cb038f74de6742)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_06cb038f74de6742)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_06cb038f74de6742)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_06cb038f74de6742)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_06cb038f74de6742)]
    #[bench::zero_run(args = (7usize), setup = setup_native_06cb038f74de6742)]
    #[bench::space_run(args = (8usize), setup = setup_native_06cb038f74de6742)]
    #[bench::newline_run(args = (9usize), setup = setup_native_06cb038f74de6742)]
    #[bench::alternating(args = (10usize), setup = setup_native_06cb038f74de6742)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_06cb038f74de6742)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_06cb038f74de6742)]
    fn native_06cb038f74de6742(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_06cb038f74de6742"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_06cb038f74de6742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_06CB038F74DE6742, GROUP_NAME, "count_rust_s_d_06cb038f74de6742")]
    #[bench::empty(args = (0usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::space_run(args = (8usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::alternating(args = (10usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_06cb038f74de6742)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_06cb038f74de6742)]
    fn rust_06cb038f74de6742(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_06cb038f74de6742"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_06cb038f74de6742(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_06CB038F74DE6742,
        GROUP_NAME,
        "count_rust_s_d_06cb038f74de6742"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_06cb038f74de6742)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_06cb038f74de6742)]
    fn reference_06cb038f74de6742(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_06cb038f74de6742"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2d2d81ba55c23bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2D2D81BA55C23BF4,
        GROUP_NAME,
        "count_pcre_p_locale_plugins_p_2d2d81ba55c23bf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::space_run(args = (8usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::alternating(args = (10usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2d2d81ba55c23bf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2d2d81ba55c23bf4)]
    fn native_2d2d81ba55c23bf4(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2d2d81ba55c23bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d2d81ba55c23bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D2D81BA55C23BF4,
        GROUP_NAME,
        "count_rust_p_locale_plugins_p_2d2d81ba55c23bf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d2d81ba55c23bf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d2d81ba55c23bf4)]
    fn rust_2d2d81ba55c23bf4(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d2d81ba55c23bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d2d81ba55c23bf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D2D81BA55C23BF4,
        GROUP_NAME,
        "count_rust_p_locale_plugins_p_2d2d81ba55c23bf4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d2d81ba55c23bf4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d2d81ba55c23bf4)]
    fn reference_2d2d81ba55c23bf4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d2d81ba55c23bf4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f71e924673ecf98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F71E924673ECF98,
        GROUP_NAME,
        "count_pcre_pattern_7f71e924673ecf98"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f71e924673ecf98)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f71e924673ecf98)]
    fn native_7f71e924673ecf98(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f71e924673ecf98"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f71e924673ecf98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F71E924673ECF98,
        GROUP_NAME,
        "count_rust_pattern_7f71e924673ecf98"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f71e924673ecf98)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f71e924673ecf98)]
    fn rust_7f71e924673ecf98(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f71e924673ecf98"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f71e924673ecf98(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F71E924673ECF98,
        GROUP_NAME,
        "count_rust_pattern_7f71e924673ecf98"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f71e924673ecf98)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f71e924673ecf98)]
    fn reference_7f71e924673ecf98(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f71e924673ecf98"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb801af0897b5364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BB801AF0897B5364, GROUP_NAME, "count_pcre_d_d_bb801af0897b5364")]
    #[bench::empty(args = (0usize), setup = setup_native_bb801af0897b5364)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb801af0897b5364)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb801af0897b5364)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb801af0897b5364)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb801af0897b5364)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb801af0897b5364)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb801af0897b5364)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb801af0897b5364)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb801af0897b5364)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb801af0897b5364)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb801af0897b5364)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb801af0897b5364)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb801af0897b5364)]
    fn native_bb801af0897b5364(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb801af0897b5364"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb801af0897b5364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB801AF0897B5364, GROUP_NAME, "count_rust_d_d_bb801af0897b5364")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb801af0897b5364)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb801af0897b5364)]
    fn rust_bb801af0897b5364(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb801af0897b5364"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb801af0897b5364(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB801AF0897B5364,
        GROUP_NAME,
        "count_rust_d_d_bb801af0897b5364"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb801af0897b5364)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb801af0897b5364)]
    fn reference_bb801af0897b5364(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb801af0897b5364"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfb34cdc12445e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFB34CDC12445E1C,
        GROUP_NAME,
        "count_pcre_s_d_d_cfb34cdc12445e1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfb34cdc12445e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfb34cdc12445e1c)]
    fn native_cfb34cdc12445e1c(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfb34cdc12445e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cfb34cdc12445e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_CFB34CDC12445E1C, GROUP_NAME, "count_rust_s_d_d_cfb34cdc12445e1c")]
    #[bench::empty(args = (0usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cfb34cdc12445e1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cfb34cdc12445e1c)]
    fn rust_cfb34cdc12445e1c(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cfb34cdc12445e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cfb34cdc12445e1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CFB34CDC12445E1C,
        GROUP_NAME,
        "count_rust_s_d_d_cfb34cdc12445e1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cfb34cdc12445e1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cfb34cdc12445e1c)]
    fn reference_cfb34cdc12445e1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cfb34cdc12445e1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ea269aa4c4f5c774(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EA269AA4C4F5C774,
        GROUP_NAME,
        "count_pcre_s_d_d_ea269aa4c4f5c774"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::space_run(args = (8usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::alternating(args = (10usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ea269aa4c4f5c774)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ea269aa4c4f5c774)]
    fn native_ea269aa4c4f5c774(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ea269aa4c4f5c774"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ea269aa4c4f5c774(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EA269AA4C4F5C774, GROUP_NAME, "count_rust_s_d_d_ea269aa4c4f5c774")]
    #[bench::empty(args = (0usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ea269aa4c4f5c774)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ea269aa4c4f5c774)]
    fn rust_ea269aa4c4f5c774(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ea269aa4c4f5c774"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ea269aa4c4f5c774(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EA269AA4C4F5C774,
        GROUP_NAME,
        "count_rust_s_d_d_ea269aa4c4f5c774"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ea269aa4c4f5c774)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ea269aa4c4f5c774)]
    fn reference_ea269aa4c4f5c774(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ea269aa4c4f5c774"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0dd3a8422249e23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0DD3A8422249E23B, GROUP_NAME, "count_pcre_s_0dd3a8422249e23b")]
    #[bench::empty(args = (0usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0dd3a8422249e23b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0dd3a8422249e23b)]
    fn native_0dd3a8422249e23b(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0dd3a8422249e23b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0dd3a8422249e23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0DD3A8422249E23B, GROUP_NAME, "count_rust_s_0dd3a8422249e23b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0dd3a8422249e23b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0dd3a8422249e23b)]
    fn rust_0dd3a8422249e23b(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0dd3a8422249e23b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0dd3a8422249e23b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0DD3A8422249E23B,
        GROUP_NAME,
        "count_rust_s_0dd3a8422249e23b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0dd3a8422249e23b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0dd3a8422249e23b)]
    fn reference_0dd3a8422249e23b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0dd3a8422249e23b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65097d08e8690c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_65097D08E8690C50, GROUP_NAME, "count_pcre_w_d_65097d08e8690c50")]
    #[bench::empty(args = (0usize), setup = setup_native_65097d08e8690c50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65097d08e8690c50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65097d08e8690c50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65097d08e8690c50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65097d08e8690c50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65097d08e8690c50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65097d08e8690c50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65097d08e8690c50)]
    #[bench::space_run(args = (8usize), setup = setup_native_65097d08e8690c50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65097d08e8690c50)]
    #[bench::alternating(args = (10usize), setup = setup_native_65097d08e8690c50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65097d08e8690c50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65097d08e8690c50)]
    fn native_65097d08e8690c50(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65097d08e8690c50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65097d08e8690c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_65097D08E8690C50, GROUP_NAME, "count_rust_w_d_65097d08e8690c50")]
    #[bench::empty(args = (0usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65097d08e8690c50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65097d08e8690c50)]
    fn rust_65097d08e8690c50(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65097d08e8690c50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65097d08e8690c50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65097D08E8690C50,
        GROUP_NAME,
        "count_rust_w_d_65097d08e8690c50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65097d08e8690c50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65097d08e8690c50)]
    fn reference_65097d08e8690c50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65097d08e8690c50"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a8649c483c871dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A8649C483C871DD,
        GROUP_NAME,
        "count_pcre_pattern_9a8649c483c871dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a8649c483c871dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a8649c483c871dd)]
    fn native_9a8649c483c871dd(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a8649c483c871dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9a8649c483c871dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9A8649C483C871DD,
        GROUP_NAME,
        "count_rust_pattern_9a8649c483c871dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9a8649c483c871dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9a8649c483c871dd)]
    fn rust_9a8649c483c871dd(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9a8649c483c871dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9a8649c483c871dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9A8649C483C871DD,
        GROUP_NAME,
        "count_rust_pattern_9a8649c483c871dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9a8649c483c871dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9a8649c483c871dd)]
    fn reference_9a8649c483c871dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9a8649c483c871dd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e462cb12217e4195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E462CB12217E4195,
        GROUP_NAME,
        "count_pcre_d_d_3_d_e462cb12217e4195"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e462cb12217e4195)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e462cb12217e4195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e462cb12217e4195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e462cb12217e4195)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e462cb12217e4195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e462cb12217e4195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e462cb12217e4195)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e462cb12217e4195)]
    #[bench::space_run(args = (8usize), setup = setup_native_e462cb12217e4195)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e462cb12217e4195)]
    #[bench::alternating(args = (10usize), setup = setup_native_e462cb12217e4195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e462cb12217e4195)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e462cb12217e4195)]
    fn native_e462cb12217e4195(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e462cb12217e4195"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e462cb12217e4195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E462CB12217E4195,
        GROUP_NAME,
        "count_rust_d_d_3_d_e462cb12217e4195"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e462cb12217e4195)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e462cb12217e4195)]
    fn rust_e462cb12217e4195(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e462cb12217e4195"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e462cb12217e4195(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E462CB12217E4195,
        GROUP_NAME,
        "count_rust_d_d_3_d_e462cb12217e4195"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e462cb12217e4195)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e462cb12217e4195)]
    fn reference_e462cb12217e4195(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e462cb12217e4195"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec2357d2920aae8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC2357D2920AAE8C,
        GROUP_NAME,
        "count_pcre_pattern_ec2357d2920aae8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec2357d2920aae8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec2357d2920aae8c)]
    fn native_ec2357d2920aae8c(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec2357d2920aae8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec2357d2920aae8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC2357D2920AAE8C,
        GROUP_NAME,
        "count_rust_pattern_ec2357d2920aae8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec2357d2920aae8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec2357d2920aae8c)]
    fn rust_ec2357d2920aae8c(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec2357d2920aae8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec2357d2920aae8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC2357D2920AAE8C,
        GROUP_NAME,
        "count_rust_pattern_ec2357d2920aae8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec2357d2920aae8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec2357d2920aae8c)]
    fn reference_ec2357d2920aae8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec2357d2920aae8c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73e179c4f9258de6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73E179C4F9258DE6,
        GROUP_NAME,
        "count_pcre_w_po_73e179c4f9258de6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::space_run(args = (8usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::alternating(args = (10usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73e179c4f9258de6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73e179c4f9258de6)]
    fn native_73e179c4f9258de6(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73e179c4f9258de6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73e179c4f9258de6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_73E179C4F9258DE6, GROUP_NAME, "count_rust_w_po_73e179c4f9258de6")]
    #[bench::empty(args = (0usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73e179c4f9258de6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73e179c4f9258de6)]
    fn rust_73e179c4f9258de6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73e179c4f9258de6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73e179c4f9258de6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73E179C4F9258DE6,
        GROUP_NAME,
        "count_rust_w_po_73e179c4f9258de6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73e179c4f9258de6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73e179c4f9258de6)]
    fn reference_73e179c4f9258de6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73e179c4f9258de6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_915f7b839f8e9fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_915F7B839F8E9FEE,
        GROUP_NAME,
        "count_pcre_feature_flag_d_edit_915f7b839f8e9fee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::space_run(args = (8usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::alternating(args = (10usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_915f7b839f8e9fee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_915f7b839f8e9fee)]
    fn native_915f7b839f8e9fee(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_915f7b839f8e9fee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_915f7b839f8e9fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_915F7B839F8E9FEE,
        GROUP_NAME,
        "count_rust_feature_flag_d_edit_915f7b839f8e9fee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_915f7b839f8e9fee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_915f7b839f8e9fee)]
    fn rust_915f7b839f8e9fee(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_915f7b839f8e9fee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_915f7b839f8e9fee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_915F7B839F8E9FEE,
        GROUP_NAME,
        "count_rust_feature_flag_d_edit_915f7b839f8e9fee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_915f7b839f8e9fee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_915f7b839f8e9fee)]
    fn reference_915f7b839f8e9fee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_915f7b839f8e9fee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0f3f699658fdceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D0F3F699658FDCEB, GROUP_NAME, "count_rust_lang_d0f3f699658fdceb")]
    #[bench::empty(args = (0usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0f3f699658fdceb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0f3f699658fdceb)]
    fn rust_d0f3f699658fdceb(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0f3f699658fdceb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0f3f699658fdceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0F3F699658FDCEB,
        GROUP_NAME,
        "count_rust_lang_d0f3f699658fdceb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0f3f699658fdceb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0f3f699658fdceb)]
    fn reference_d0f3f699658fdceb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0f3f699658fdceb"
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
                criterion::BenchmarkId::new(NATIVE_8294C2FFE2EAA45B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8294c2ffe2eaa45b(regime);
                    bencher.iter(|| native_8294c2ffe2eaa45b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8294C2FFE2EAA45B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8294c2ffe2eaa45b(regime);
                    bencher.iter(|| rust_8294c2ffe2eaa45b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8294C2FFE2EAA45B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8294c2ffe2eaa45b(regime);
                    bencher.iter(|| reference_8294c2ffe2eaa45b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4275D45BAEEDC0A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4275d45baeedc0a3(regime);
                    bencher.iter(|| native_4275d45baeedc0a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4275D45BAEEDC0A3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4275d45baeedc0a3(regime);
                    bencher.iter(|| rust_4275d45baeedc0a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4275D45BAEEDC0A3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4275d45baeedc0a3(regime);
                    bencher.iter(|| reference_4275d45baeedc0a3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AD27923F9BB4025D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad27923f9bb4025d(regime);
                    bencher.iter(|| native_ad27923f9bb4025d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD27923F9BB4025D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad27923f9bb4025d(regime);
                    bencher.iter(|| rust_ad27923f9bb4025d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD27923F9BB4025D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad27923f9bb4025d(regime);
                    bencher.iter(|| reference_ad27923f9bb4025d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F31B9F334D300450.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f31b9f334d300450(regime);
                    bencher.iter(|| native_f31b9f334d300450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F31B9F334D300450.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f31b9f334d300450(regime);
                    bencher.iter(|| rust_f31b9f334d300450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F31B9F334D300450.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f31b9f334d300450(regime);
                    bencher.iter(|| reference_f31b9f334d300450(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_038F3D1EF0EA69E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_038f3d1ef0ea69e0(regime);
                    bencher.iter(|| native_038f3d1ef0ea69e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_038F3D1EF0EA69E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_038f3d1ef0ea69e0(regime);
                    bencher.iter(|| rust_038f3d1ef0ea69e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_038F3D1EF0EA69E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_038f3d1ef0ea69e0(regime);
                    bencher.iter(|| reference_038f3d1ef0ea69e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_839C202502CBC738.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_839c202502cbc738(regime);
                    bencher.iter(|| native_839c202502cbc738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_839C202502CBC738.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_839c202502cbc738(regime);
                    bencher.iter(|| rust_839c202502cbc738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_839C202502CBC738.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_839c202502cbc738(regime);
                    bencher.iter(|| reference_839c202502cbc738(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09DB3C65A0B8C7DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09db3c65a0b8c7df(regime);
                    bencher.iter(|| native_09db3c65a0b8c7df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_09DB3C65A0B8C7DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_09db3c65a0b8c7df(regime);
                    bencher.iter(|| rust_09db3c65a0b8c7df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_09DB3C65A0B8C7DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_09db3c65a0b8c7df(regime);
                    bencher.iter(|| reference_09db3c65a0b8c7df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1783CE66F77F8EA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1783ce66f77f8ea2(regime);
                    bencher.iter(|| native_1783ce66f77f8ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1783CE66F77F8EA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1783ce66f77f8ea2(regime);
                    bencher.iter(|| rust_1783ce66f77f8ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1783CE66F77F8EA2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1783ce66f77f8ea2(regime);
                    bencher.iter(|| reference_1783ce66f77f8ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3517D4B98D19945.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3517d4b98d19945(regime);
                    bencher.iter(|| native_f3517d4b98d19945(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3517D4B98D19945.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3517d4b98d19945(regime);
                    bencher.iter(|| rust_f3517d4b98d19945(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3517D4B98D19945.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3517d4b98d19945(regime);
                    bencher.iter(|| reference_f3517d4b98d19945(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE8B2AF4BC66CBBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe8b2af4bc66cbba(regime);
                    bencher.iter(|| native_fe8b2af4bc66cbba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE8B2AF4BC66CBBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe8b2af4bc66cbba(regime);
                    bencher.iter(|| rust_fe8b2af4bc66cbba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE8B2AF4BC66CBBA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe8b2af4bc66cbba(regime);
                    bencher.iter(|| reference_fe8b2af4bc66cbba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BADA9A71AA6ADACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bada9a71aa6adacb(regime);
                    bencher.iter(|| native_bada9a71aa6adacb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BADA9A71AA6ADACB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bada9a71aa6adacb(regime);
                    bencher.iter(|| rust_bada9a71aa6adacb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BADA9A71AA6ADACB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bada9a71aa6adacb(regime);
                    bencher.iter(|| reference_bada9a71aa6adacb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7BCC9DE4797083B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7bcc9de4797083b4(regime);
                    bencher.iter(|| native_7bcc9de4797083b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7BCC9DE4797083B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7bcc9de4797083b4(regime);
                    bencher.iter(|| rust_7bcc9de4797083b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7BCC9DE4797083B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7bcc9de4797083b4(regime);
                    bencher.iter(|| reference_7bcc9de4797083b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35E78242F2F9BE03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35e78242f2f9be03(regime);
                    bencher.iter(|| native_35e78242f2f9be03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35E78242F2F9BE03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35e78242f2f9be03(regime);
                    bencher.iter(|| rust_35e78242f2f9be03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35E78242F2F9BE03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35e78242f2f9be03(regime);
                    bencher.iter(|| reference_35e78242f2f9be03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F64E93E2B285C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f64e93e2b285c8e(regime);
                    bencher.iter(|| native_7f64e93e2b285c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F64E93E2B285C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f64e93e2b285c8e(regime);
                    bencher.iter(|| rust_7f64e93e2b285c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F64E93E2B285C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f64e93e2b285c8e(regime);
                    bencher.iter(|| reference_7f64e93e2b285c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AFBDF4C342C88C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_afbdf4c342c88c8e(regime);
                    bencher.iter(|| native_afbdf4c342c88c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AFBDF4C342C88C8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_afbdf4c342c88c8e(regime);
                    bencher.iter(|| rust_afbdf4c342c88c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AFBDF4C342C88C8E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_afbdf4c342c88c8e(regime);
                    bencher.iter(|| reference_afbdf4c342c88c8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E5D85113B63FC979.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e5d85113b63fc979(regime);
                    bencher.iter(|| native_e5d85113b63fc979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5D85113B63FC979.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5d85113b63fc979(regime);
                    bencher.iter(|| rust_e5d85113b63fc979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5D85113B63FC979.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5d85113b63fc979(regime);
                    bencher.iter(|| reference_e5d85113b63fc979(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C60FEE20EE4672CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c60fee20ee4672cf(regime);
                    bencher.iter(|| native_c60fee20ee4672cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C60FEE20EE4672CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c60fee20ee4672cf(regime);
                    bencher.iter(|| rust_c60fee20ee4672cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C60FEE20EE4672CF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c60fee20ee4672cf(regime);
                    bencher.iter(|| reference_c60fee20ee4672cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C2C1AF96CB90BEF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c2c1af96cb90bef1(regime);
                    bencher.iter(|| native_c2c1af96cb90bef1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C2C1AF96CB90BEF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c2c1af96cb90bef1(regime);
                    bencher.iter(|| rust_c2c1af96cb90bef1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C2C1AF96CB90BEF1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c2c1af96cb90bef1(regime);
                    bencher.iter(|| reference_c2c1af96cb90bef1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_06CB038F74DE6742.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_06cb038f74de6742(regime);
                    bencher.iter(|| native_06cb038f74de6742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_06CB038F74DE6742.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_06cb038f74de6742(regime);
                    bencher.iter(|| rust_06cb038f74de6742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_06CB038F74DE6742.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_06cb038f74de6742(regime);
                    bencher.iter(|| reference_06cb038f74de6742(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2D2D81BA55C23BF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2d2d81ba55c23bf4(regime);
                    bencher.iter(|| native_2d2d81ba55c23bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D2D81BA55C23BF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d2d81ba55c23bf4(regime);
                    bencher.iter(|| rust_2d2d81ba55c23bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D2D81BA55C23BF4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d2d81ba55c23bf4(regime);
                    bencher.iter(|| reference_2d2d81ba55c23bf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F71E924673ECF98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f71e924673ecf98(regime);
                    bencher.iter(|| native_7f71e924673ecf98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F71E924673ECF98.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f71e924673ecf98(regime);
                    bencher.iter(|| rust_7f71e924673ecf98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F71E924673ECF98.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f71e924673ecf98(regime);
                    bencher.iter(|| reference_7f71e924673ecf98(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB801AF0897B5364.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb801af0897b5364(regime);
                    bencher.iter(|| native_bb801af0897b5364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB801AF0897B5364.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb801af0897b5364(regime);
                    bencher.iter(|| rust_bb801af0897b5364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB801AF0897B5364.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb801af0897b5364(regime);
                    bencher.iter(|| reference_bb801af0897b5364(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFB34CDC12445E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfb34cdc12445e1c(regime);
                    bencher.iter(|| native_cfb34cdc12445e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CFB34CDC12445E1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cfb34cdc12445e1c(regime);
                    bencher.iter(|| rust_cfb34cdc12445e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CFB34CDC12445E1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cfb34cdc12445e1c(regime);
                    bencher.iter(|| reference_cfb34cdc12445e1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EA269AA4C4F5C774.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ea269aa4c4f5c774(regime);
                    bencher.iter(|| native_ea269aa4c4f5c774(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EA269AA4C4F5C774.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ea269aa4c4f5c774(regime);
                    bencher.iter(|| rust_ea269aa4c4f5c774(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EA269AA4C4F5C774.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ea269aa4c4f5c774(regime);
                    bencher.iter(|| reference_ea269aa4c4f5c774(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0DD3A8422249E23B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0dd3a8422249e23b(regime);
                    bencher.iter(|| native_0dd3a8422249e23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0DD3A8422249E23B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0dd3a8422249e23b(regime);
                    bencher.iter(|| rust_0dd3a8422249e23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0DD3A8422249E23B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0dd3a8422249e23b(regime);
                    bencher.iter(|| reference_0dd3a8422249e23b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65097D08E8690C50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65097d08e8690c50(regime);
                    bencher.iter(|| native_65097d08e8690c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65097D08E8690C50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65097d08e8690c50(regime);
                    bencher.iter(|| rust_65097d08e8690c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65097D08E8690C50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65097d08e8690c50(regime);
                    bencher.iter(|| reference_65097d08e8690c50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A8649C483C871DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a8649c483c871dd(regime);
                    bencher.iter(|| native_9a8649c483c871dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9A8649C483C871DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9a8649c483c871dd(regime);
                    bencher.iter(|| rust_9a8649c483c871dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9A8649C483C871DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9a8649c483c871dd(regime);
                    bencher.iter(|| reference_9a8649c483c871dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E462CB12217E4195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e462cb12217e4195(regime);
                    bencher.iter(|| native_e462cb12217e4195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E462CB12217E4195.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e462cb12217e4195(regime);
                    bencher.iter(|| rust_e462cb12217e4195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E462CB12217E4195.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e462cb12217e4195(regime);
                    bencher.iter(|| reference_e462cb12217e4195(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC2357D2920AAE8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec2357d2920aae8c(regime);
                    bencher.iter(|| native_ec2357d2920aae8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC2357D2920AAE8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec2357d2920aae8c(regime);
                    bencher.iter(|| rust_ec2357d2920aae8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC2357D2920AAE8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec2357d2920aae8c(regime);
                    bencher.iter(|| reference_ec2357d2920aae8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73E179C4F9258DE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73e179c4f9258de6(regime);
                    bencher.iter(|| native_73e179c4f9258de6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73E179C4F9258DE6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73e179c4f9258de6(regime);
                    bencher.iter(|| rust_73e179c4f9258de6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73E179C4F9258DE6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73e179c4f9258de6(regime);
                    bencher.iter(|| reference_73e179c4f9258de6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_915F7B839F8E9FEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_915f7b839f8e9fee(regime);
                    bencher.iter(|| native_915f7b839f8e9fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_915F7B839F8E9FEE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_915f7b839f8e9fee(regime);
                    bencher.iter(|| rust_915f7b839f8e9fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_915F7B839F8E9FEE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_915f7b839f8e9fee(regime);
                    bencher.iter(|| reference_915f7b839f8e9fee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0F3F699658FDCEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0f3f699658fdceb(regime);
                    bencher.iter(|| rust_d0f3f699658fdceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0F3F699658FDCEB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0f3f699658fdceb(regime);
                    bencher.iter(|| reference_d0f3f699658fdceb(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_8294C2FFE2EAA45B , RUST_8294C2FFE2EAA45B , REFERENCE_8294C2FFE2EAA45B , NATIVE_4275D45BAEEDC0A3 , RUST_4275D45BAEEDC0A3 , REFERENCE_4275D45BAEEDC0A3 , NATIVE_AD27923F9BB4025D , RUST_AD27923F9BB4025D , REFERENCE_AD27923F9BB4025D , NATIVE_F31B9F334D300450 , RUST_F31B9F334D300450 , REFERENCE_F31B9F334D300450 , NATIVE_038F3D1EF0EA69E0 , RUST_038F3D1EF0EA69E0 , REFERENCE_038F3D1EF0EA69E0 , NATIVE_839C202502CBC738 , RUST_839C202502CBC738 , REFERENCE_839C202502CBC738 , NATIVE_09DB3C65A0B8C7DF , RUST_09DB3C65A0B8C7DF , REFERENCE_09DB3C65A0B8C7DF , NATIVE_1783CE66F77F8EA2 , RUST_1783CE66F77F8EA2 , REFERENCE_1783CE66F77F8EA2 , NATIVE_F3517D4B98D19945 , RUST_F3517D4B98D19945 , REFERENCE_F3517D4B98D19945 , NATIVE_FE8B2AF4BC66CBBA , RUST_FE8B2AF4BC66CBBA , REFERENCE_FE8B2AF4BC66CBBA , NATIVE_BADA9A71AA6ADACB , RUST_BADA9A71AA6ADACB , REFERENCE_BADA9A71AA6ADACB , NATIVE_7BCC9DE4797083B4 , RUST_7BCC9DE4797083B4 , REFERENCE_7BCC9DE4797083B4 , NATIVE_35E78242F2F9BE03 , RUST_35E78242F2F9BE03 , REFERENCE_35E78242F2F9BE03 , NATIVE_7F64E93E2B285C8E , RUST_7F64E93E2B285C8E , REFERENCE_7F64E93E2B285C8E , NATIVE_AFBDF4C342C88C8E , RUST_AFBDF4C342C88C8E , REFERENCE_AFBDF4C342C88C8E , NATIVE_E5D85113B63FC979 , RUST_E5D85113B63FC979 , REFERENCE_E5D85113B63FC979 , NATIVE_C60FEE20EE4672CF , RUST_C60FEE20EE4672CF , REFERENCE_C60FEE20EE4672CF , NATIVE_C2C1AF96CB90BEF1 , RUST_C2C1AF96CB90BEF1 , REFERENCE_C2C1AF96CB90BEF1 , NATIVE_06CB038F74DE6742 , RUST_06CB038F74DE6742 , REFERENCE_06CB038F74DE6742 , NATIVE_2D2D81BA55C23BF4 , RUST_2D2D81BA55C23BF4 , REFERENCE_2D2D81BA55C23BF4 , NATIVE_7F71E924673ECF98 , RUST_7F71E924673ECF98 , REFERENCE_7F71E924673ECF98 , NATIVE_BB801AF0897B5364 , RUST_BB801AF0897B5364 , REFERENCE_BB801AF0897B5364 , NATIVE_CFB34CDC12445E1C , RUST_CFB34CDC12445E1C , REFERENCE_CFB34CDC12445E1C , NATIVE_EA269AA4C4F5C774 , RUST_EA269AA4C4F5C774 , REFERENCE_EA269AA4C4F5C774 , NATIVE_0DD3A8422249E23B , RUST_0DD3A8422249E23B , REFERENCE_0DD3A8422249E23B , NATIVE_65097D08E8690C50 , RUST_65097D08E8690C50 , REFERENCE_65097D08E8690C50 , NATIVE_9A8649C483C871DD , RUST_9A8649C483C871DD , REFERENCE_9A8649C483C871DD , NATIVE_E462CB12217E4195 , RUST_E462CB12217E4195 , REFERENCE_E462CB12217E4195 , NATIVE_EC2357D2920AAE8C , RUST_EC2357D2920AAE8C , REFERENCE_EC2357D2920AAE8C , NATIVE_73E179C4F9258DE6 , RUST_73E179C4F9258DE6 , REFERENCE_73E179C4F9258DE6 , NATIVE_915F7B839F8E9FEE , RUST_915F7B839F8E9FEE , REFERENCE_915F7B839F8E9FEE , RUST_D0F3F699658FDCEB , REFERENCE_D0F3F699658FDCEB] , } , } ,);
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
