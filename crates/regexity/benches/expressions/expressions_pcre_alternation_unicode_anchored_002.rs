//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_unicode_anchored_002";
regexity::regex!(Native0, "^(RSSRadio)[ /]?(\\d+|)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^(RSSRadio)[ /]?(\\d+|)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(
    Native1,
    "^(JUC).{0,200}; ?U; ?(?:Android|)(\\d+)\\.(\\d+)(?:[\\.\\-]([a-z0-9]{1,100})|)",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Rust1,
    "^(JUC).{0,200}; ?U; ?(?:Android|)(\\d+)\\.(\\d+)(?:[\\.\\-]([a-z0-9]{1,100})|)",
    dialect = Rust
);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(
    Native2,
    "^(S3 Browser) (\\d+)[.-](\\d+)[.-](\\d+)(?:\\s*https?://s3browser\\.com|)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Rust2,
    "^(S3 Browser) (\\d+)[.-](\\d+)[.-](\\d+)(?:\\s*https?://s3browser\\.com|)",
    dialect = Rust
);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^(Cyberduck)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.\\d+|)",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^(Cyberduck)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.\\d+|)",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "^(Luminary)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "^(Luminary)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^(HTC) Streaming Player \\S+ / \\S+ / \\S+ / (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "^(HTC) Streaming Player \\S+ / \\S+ / \\S+ / (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^(([^a-z])|(\\^[a-z_]+))\\z", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^(([^a-z])|(\\^[a-z_]+))\\z", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^([a-z][a-z0-9.+-]+:|//|#).+", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^([a-z][a-z0-9.+-]+:|//|#).+", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^([a-z\\d.-]*|\\[[a-f\\d:]+\\])$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^([a-z\\d.-]*|\\[[a-f\\d:]+\\])$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\A(typed|.*rubocop):.*", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\A(typed|.*rubocop):.*", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^(\\$this|\\\\?[a-zA-Z_\\x7f-\\xff][\\\\\\-0-9a-zA-Z_\\x7f-\\xff]*)$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^(\\$this|\\\\?[a-zA-Z_\\x7f-\\xff][\\\\\\-0-9a-zA-Z_\\x7f-\\xff]*)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^(MID7500|MID\\d+) Mozilla/5\\.0 \\(iPad;",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^(MID7500|MID\\d+) Mozilla/5\\.0 \\(iPad;",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^(post_update_|update_\\d+$)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^(post_update_|update_\\d+$)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^(send|plugin.enigmaimport|plugin.enigmakeys)$",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^(send|plugin.enigmaimport|plugin.enigmakeys)$",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^(Location: |URI:)\\s+(.*)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^(Location: |URI:)\\s+(.*)", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^(CREATE|ALTER)\\s+(VIEW|TABLE|DATABASE|SCHEMA)\\s+",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "^(CREATE|ALTER)\\s+(VIEW|TABLE|DATABASE|SCHEMA)\\s+",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(Location:|URI:)[ ]+(.*)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(Location:|URI:)[ ]+(.*)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^(bPod|Player FM) BMID/(\\S+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^(bPod|Player FM) BMID/(\\S+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^(iBrowser|iRAPP)/(\\d+).(\\d+)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^(iBrowser|iRAPP)/(\\d+).(\\d+)", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^(AlexaMediaPlayer|VLC)/(\\d+)\\.(\\d+)\\.([^.\\s]+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^(AlexaMediaPlayer|VLC)/(\\d+)\\.(\\d+)\\.([^.\\s]+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "^(Peapod|Liferea)/([^.\\s]+)\\.([^.\\s]+|)\\.?([^.\\s]+|)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "^(Peapod|Liferea)/([^.\\s]+)\\.([^.\\s]+|)\\.?([^.\\s]+|)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^(set|enum)\\((.+)\\)$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^(set|enum)\\((.+)\\)$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(name|filename)\\*([0-9]*)\\*?=\"*([^\"]+)\"*",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(name|filename)\\*([0-9]*)\\*?=\"*([^\"]+)\"*",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^(text|application)\\/(.*)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^(text|application)\\/(.*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "^(http|ftp)://ftp\\.gnome\\.org/pub/gnome/(.*)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "^(http|ftp)://ftp\\.gnome\\.org/pub/gnome/(.*)",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^(http|https):\\/\\/[^\\/]+", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^(http|https):\\/\\/[^\\/]+", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^(ViaFree|Viafree)-(?:tvOS-)?[A-Z]{2}/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^(ViaFree|Viafree)-(?:tvOS-)?[A-Z]{2}/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "^(DROP|SET|RESET)\\s+", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "^(DROP|SET|RESET)\\s+", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "^(length|count|value)\\s*\\([^)]*\\)$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "^(length|count|value)\\s*\\([^)]*\\)$",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^(http|https|ftp):.+", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^(http|https|ftp):.+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^(lua|perl|python|ruby)(\\d*)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^(lua|perl|python|ruby)(\\d*)", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "\\A(changelog|history|changes|news)[^/]*\\z",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "\\A(changelog|history|changes|news)[^/]*\\z",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 9588usize,
        id: "0c3183f5904101cb",
        pattern: "^(RSSRadio)[ /]?(\\d+|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9563usize,
        id: "1a62ee2b6cf3b76a",
        pattern: "^(JUC).{0,200}; ?U; ?(?:Android|)(\\d+)\\.(\\d+)(?:[\\.\\-]([a-z0-9]{1,100})|)",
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
        index: 9594usize,
        id: "7f774869969ba4b0",
        pattern: "^(S3 Browser) (\\d+)[.-](\\d+)[.-](\\d+)(?:\\s*https?://s3browser\\.com|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9539usize,
        id: "659efa6e5caa897c",
        pattern: "^(Cyberduck)/(\\d+)\\.(\\d+)\\.(\\d+)(?:\\.\\d+|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9571usize,
        id: "e0809ddf24a8146e",
        pattern: "^(Luminary)/(\\d+)(?:\\.(\\d+)|)(?:\\.(\\d+)|)",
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
        index: 9559usize,
        id: "baff5c6aef8915e1",
        pattern: "^(HTC) Streaming Player \\S+ / \\S+ / \\S+ / (\\d+)\\.(\\d+)(?:\\.(\\d+)|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 8809usize,
        id: "900cd5a628c078f0",
        pattern: "^(([^a-z])|(\\^[a-z_]+))\\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/lib/Symbol.pm",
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
        index: 9871usize,
        id: "8bd811303c3716e3",
        pattern: "^([a-z][a-z0-9.+-]+:|//|#).+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 9858usize,
        id: "204a83e63ea1ae6c",
        pattern: "^([a-z\\d.-]*|\\[[a-f\\d:]+\\])$",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
        index: 7056usize,
        id: "7e9a14e94ce97d39",
        pattern: "\\A(typed|.*rubocop):.*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/yard/docstring_parser.rb",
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
        index: 9879usize,
        id: "e81997469dbb6f9e",
        pattern: "^(\\$this|\\\\?[a-zA-Z_\\x7f-\\xff][\\\\\\-0-9a-zA-Z_\\x7f-\\xff]*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Type/TypeParser.php",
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
        index: 9573usize,
        id: "3b496e608afbdc58",
        pattern: "^(MID7500|MID\\d+) Mozilla/5\\.0 \\(iPad;",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10244usize,
        id: "7416a5783b95e130",
        pattern: "^(post_update_|update_\\d+$)",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Core/Hook/HookCollectorPass.php",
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
        index: 10255usize,
        id: "6227238134f97b89",
        pattern: "^(send|plugin.enigmaimport|plugin.enigmakeys)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/enigma/lib/enigma_ui.php",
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
        index: 9568usize,
        id: "50f8b962fbb0ef7a",
        pattern: "^(Location: |URI:)\\s+(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 9537usize,
        id: "8d543728f09d15b2",
        pattern: "^(CREATE|ALTER)\\s+(VIEW|TABLE|DATABASE|SCHEMA)\\s+",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Controllers/Import/ImportController.php",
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
        index: 9570usize,
        id: "c0364ead836d8e9d",
        pattern: "^(Location:|URI:)[ ]+(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 10114usize,
        id: "e778ff1470092dcf",
        pattern: "^(bPod|Player FM) BMID/(\\S+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10200usize,
        id: "e6e874eb1f2d3046",
        pattern: "^(iBrowser|iRAPP)/(\\d+).(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9531usize,
        id: "cd58cc3be9a9e7bf",
        pattern: "^(AlexaMediaPlayer|VLC)/(\\d+)\\.(\\d+)\\.([^.\\s]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9583usize,
        id: "6d73f0dd5b732622",
        pattern: "^(Peapod|Liferea)/([^.\\s]+)\\.([^.\\s]+|)\\.?([^.\\s]+|)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 10256usize,
        id: "7e8fda2df98d6bec",
        pattern: "^(set|enum)\\((.+)\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Table/Table.php",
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
        index: 10229usize,
        id: "46bf167f29d2ad6f",
        pattern: "^(name|filename)\\*([0-9]*)\\*?=\"*([^\"]+)\"*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message_part.php",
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
        index: 10266usize,
        id: "b7260b2b6f8a7567",
        pattern: "^(text|application)\\/(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap.php",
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
        index: 10185usize,
        id: "fe1b289cd734cabb",
        pattern: "^(http|ftp)://ftp\\.gnome\\.org/pub/gnome/(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 10191usize,
        id: "59328fed48f47fb5",
        pattern: "^(http|https):\\/\\/[^\\/]+",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/web/Request.php",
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
        index: 9608usize,
        id: "930e78151691f58a",
        pattern: "^(ViaFree|Viafree)-(?:tvOS-)?[A-Z]{2}/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9544usize,
        id: "8b2749b7a086daae",
        pattern: "^(DROP|SET|RESET)\\s+",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/pgsql/QueryBuilder.php",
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
        index: 10221usize,
        id: "7b2dd75d37a03969",
        pattern: "^(length|count|value)\\s*\\([^)]*\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
        index: 10194usize,
        id: "379d2ae4119ec8f4",
        pattern: "^(http|https|ftp):.+",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 10224usize,
        id: "c55d74a619add052",
        pattern: "^(lua|perl|python|ruby)(\\d*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 7047usize,
        id: "d6b813a48dc57d36",
        pattern: "\\A(changelog|history|changes|news)[^/]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/file_detector.rb",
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
    fn setup_native_0c3183f5904101cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C3183F5904101CB,
        GROUP_NAME,
        "count_pcre_rssradio_d_0c3183f5904101cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c3183f5904101cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c3183f5904101cb)]
    fn native_0c3183f5904101cb(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c3183f5904101cb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c3183f5904101cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C3183F5904101CB,
        GROUP_NAME,
        "count_rust_rssradio_d_0c3183f5904101cb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c3183f5904101cb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c3183f5904101cb)]
    fn rust_0c3183f5904101cb(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c3183f5904101cb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c3183f5904101cb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C3183F5904101CB,
        GROUP_NAME,
        "count_rust_rssradio_d_0c3183f5904101cb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c3183f5904101cb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c3183f5904101cb)]
    fn reference_0c3183f5904101cb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c3183f5904101cb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1a62ee2b6cf3b76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1A62EE2B6CF3B76A,
        GROUP_NAME,
        "count_pcre_juc_0_200_u_1a62ee2b6cf3b76a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::space_run(args = (8usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::alternating(args = (10usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1a62ee2b6cf3b76a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1a62ee2b6cf3b76a)]
    fn native_1a62ee2b6cf3b76a(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1a62ee2b6cf3b76a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a62ee2b6cf3b76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A62EE2B6CF3B76A,
        GROUP_NAME,
        "count_rust_juc_0_200_u_1a62ee2b6cf3b76a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a62ee2b6cf3b76a)]
    fn rust_1a62ee2b6cf3b76a(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a62ee2b6cf3b76a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a62ee2b6cf3b76a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A62EE2B6CF3B76A,
        GROUP_NAME,
        "count_rust_juc_0_200_u_1a62ee2b6cf3b76a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a62ee2b6cf3b76a)]
    fn reference_1a62ee2b6cf3b76a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a62ee2b6cf3b76a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7f774869969ba4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7F774869969BA4B0,
        GROUP_NAME,
        "count_pcre_s3_browser_d_d_7f774869969ba4b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::space_run(args = (8usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::alternating(args = (10usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7f774869969ba4b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7f774869969ba4b0)]
    fn native_7f774869969ba4b0(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7f774869969ba4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7f774869969ba4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7F774869969BA4B0,
        GROUP_NAME,
        "count_rust_s3_browser_d_d_7f774869969ba4b0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7f774869969ba4b0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7f774869969ba4b0)]
    fn rust_7f774869969ba4b0(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7f774869969ba4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7f774869969ba4b0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7F774869969BA4B0,
        GROUP_NAME,
        "count_rust_s3_browser_d_d_7f774869969ba4b0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7f774869969ba4b0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7f774869969ba4b0)]
    fn reference_7f774869969ba4b0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7f774869969ba4b0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_659efa6e5caa897c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_659EFA6E5CAA897C,
        GROUP_NAME,
        "count_pcre_cyberduck_d_d_d_659efa6e5caa897c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::space_run(args = (8usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::alternating(args = (10usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_659efa6e5caa897c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_659efa6e5caa897c)]
    fn native_659efa6e5caa897c(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_659efa6e5caa897c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_659efa6e5caa897c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_659EFA6E5CAA897C,
        GROUP_NAME,
        "count_rust_cyberduck_d_d_d_659efa6e5caa897c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_659efa6e5caa897c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_659efa6e5caa897c)]
    fn rust_659efa6e5caa897c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_659efa6e5caa897c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_659efa6e5caa897c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_659EFA6E5CAA897C,
        GROUP_NAME,
        "count_rust_cyberduck_d_d_d_659efa6e5caa897c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_659efa6e5caa897c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_659efa6e5caa897c)]
    fn reference_659efa6e5caa897c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_659efa6e5caa897c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0809ddf24a8146e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0809DDF24A8146E,
        GROUP_NAME,
        "count_pcre_luminary_d_d_d_e0809ddf24a8146e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0809ddf24a8146e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0809ddf24a8146e)]
    fn native_e0809ddf24a8146e(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0809ddf24a8146e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0809ddf24a8146e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0809DDF24A8146E,
        GROUP_NAME,
        "count_rust_luminary_d_d_d_e0809ddf24a8146e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0809ddf24a8146e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0809ddf24a8146e)]
    fn rust_e0809ddf24a8146e(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0809ddf24a8146e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0809ddf24a8146e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0809DDF24A8146E,
        GROUP_NAME,
        "count_rust_luminary_d_d_d_e0809ddf24a8146e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0809ddf24a8146e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0809ddf24a8146e)]
    fn reference_e0809ddf24a8146e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0809ddf24a8146e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baff5c6aef8915e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAFF5C6AEF8915E1,
        GROUP_NAME,
        "count_pcre_htc_streaming_player_s_baff5c6aef8915e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::space_run(args = (8usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::alternating(args = (10usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baff5c6aef8915e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baff5c6aef8915e1)]
    fn native_baff5c6aef8915e1(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baff5c6aef8915e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_baff5c6aef8915e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BAFF5C6AEF8915E1,
        GROUP_NAME,
        "count_rust_htc_streaming_player_s_baff5c6aef8915e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_baff5c6aef8915e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_baff5c6aef8915e1)]
    fn rust_baff5c6aef8915e1(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_baff5c6aef8915e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_baff5c6aef8915e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BAFF5C6AEF8915E1,
        GROUP_NAME,
        "count_rust_htc_streaming_player_s_baff5c6aef8915e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_baff5c6aef8915e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_baff5c6aef8915e1)]
    fn reference_baff5c6aef8915e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_baff5c6aef8915e1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_900cd5a628c078f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_900CD5A628C078F0,
        GROUP_NAME,
        "count_pcre_a_z_a_z_900cd5a628c078f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::space_run(args = (8usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::alternating(args = (10usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_900cd5a628c078f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_900cd5a628c078f0)]
    fn native_900cd5a628c078f0(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_900cd5a628c078f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_900cd5a628c078f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_900CD5A628C078F0,
        GROUP_NAME,
        "count_rust_a_z_a_z_900cd5a628c078f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_900cd5a628c078f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_900cd5a628c078f0)]
    fn rust_900cd5a628c078f0(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_900cd5a628c078f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_900cd5a628c078f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_900CD5A628C078F0,
        GROUP_NAME,
        "count_rust_a_z_a_z_900cd5a628c078f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_900cd5a628c078f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_900cd5a628c078f0)]
    fn reference_900cd5a628c078f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_900cd5a628c078f0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8bd811303c3716e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8BD811303C3716E3,
        GROUP_NAME,
        "count_pcre_a_z_a_z0_8bd811303c3716e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8bd811303c3716e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8bd811303c3716e3)]
    fn native_8bd811303c3716e3(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8bd811303c3716e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8bd811303c3716e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8BD811303C3716E3,
        GROUP_NAME,
        "count_rust_a_z_a_z0_8bd811303c3716e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8bd811303c3716e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8bd811303c3716e3)]
    fn rust_8bd811303c3716e3(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8bd811303c3716e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8bd811303c3716e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8BD811303C3716E3,
        GROUP_NAME,
        "count_rust_a_z_a_z0_8bd811303c3716e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8bd811303c3716e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8bd811303c3716e3)]
    fn reference_8bd811303c3716e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8bd811303c3716e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_204a83e63ea1ae6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_204A83E63EA1AE6C,
        GROUP_NAME,
        "count_pcre_a_z_d_a_204a83e63ea1ae6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::space_run(args = (8usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::alternating(args = (10usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_204a83e63ea1ae6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_204a83e63ea1ae6c)]
    fn native_204a83e63ea1ae6c(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_204a83e63ea1ae6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_204a83e63ea1ae6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_204A83E63EA1AE6C,
        GROUP_NAME,
        "count_rust_a_z_d_a_204a83e63ea1ae6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_204a83e63ea1ae6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_204a83e63ea1ae6c)]
    fn rust_204a83e63ea1ae6c(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_204a83e63ea1ae6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_204a83e63ea1ae6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_204A83E63EA1AE6C,
        GROUP_NAME,
        "count_rust_a_z_d_a_204a83e63ea1ae6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_204a83e63ea1ae6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_204a83e63ea1ae6c)]
    fn reference_204a83e63ea1ae6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_204a83e63ea1ae6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e9a14e94ce97d39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E9A14E94CE97D39,
        GROUP_NAME,
        "count_rust_a_typed_rubocop_7e9a14e94ce97d39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e9a14e94ce97d39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e9a14e94ce97d39)]
    fn rust_7e9a14e94ce97d39(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e9a14e94ce97d39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e9a14e94ce97d39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E9A14E94CE97D39,
        GROUP_NAME,
        "count_rust_a_typed_rubocop_7e9a14e94ce97d39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e9a14e94ce97d39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e9a14e94ce97d39)]
    fn reference_7e9a14e94ce97d39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e9a14e94ce97d39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e81997469dbb6f9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E81997469DBB6F9E,
        GROUP_NAME,
        "count_pcre_this_a_za_z_e81997469dbb6f9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::space_run(args = (8usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::alternating(args = (10usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e81997469dbb6f9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e81997469dbb6f9e)]
    fn native_e81997469dbb6f9e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e81997469dbb6f9e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e81997469dbb6f9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E81997469DBB6F9E,
        GROUP_NAME,
        "count_rust_this_a_za_z_e81997469dbb6f9e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e81997469dbb6f9e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e81997469dbb6f9e)]
    fn rust_e81997469dbb6f9e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e81997469dbb6f9e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e81997469dbb6f9e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E81997469DBB6F9E,
        GROUP_NAME,
        "count_rust_this_a_za_z_e81997469dbb6f9e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e81997469dbb6f9e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e81997469dbb6f9e)]
    fn reference_e81997469dbb6f9e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e81997469dbb6f9e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b496e608afbdc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B496E608AFBDC58,
        GROUP_NAME,
        "count_pcre_mid7500_mid_d_mozilla_3b496e608afbdc58"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b496e608afbdc58)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b496e608afbdc58)]
    fn native_3b496e608afbdc58(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b496e608afbdc58"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b496e608afbdc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B496E608AFBDC58,
        GROUP_NAME,
        "count_rust_mid7500_mid_d_mozilla_3b496e608afbdc58"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b496e608afbdc58)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b496e608afbdc58)]
    fn rust_3b496e608afbdc58(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b496e608afbdc58"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b496e608afbdc58(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B496E608AFBDC58,
        GROUP_NAME,
        "count_rust_mid7500_mid_d_mozilla_3b496e608afbdc58"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b496e608afbdc58)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b496e608afbdc58)]
    fn reference_3b496e608afbdc58(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b496e608afbdc58"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7416a5783b95e130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7416A5783B95E130,
        GROUP_NAME,
        "count_pcre_post_update_update_d_7416a5783b95e130"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7416a5783b95e130)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7416a5783b95e130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7416a5783b95e130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7416a5783b95e130)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7416a5783b95e130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7416a5783b95e130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7416a5783b95e130)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7416a5783b95e130)]
    #[bench::space_run(args = (8usize), setup = setup_native_7416a5783b95e130)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7416a5783b95e130)]
    #[bench::alternating(args = (10usize), setup = setup_native_7416a5783b95e130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7416a5783b95e130)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7416a5783b95e130)]
    fn native_7416a5783b95e130(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7416a5783b95e130"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7416a5783b95e130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7416A5783B95E130,
        GROUP_NAME,
        "count_rust_post_update_update_d_7416a5783b95e130"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7416a5783b95e130)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7416a5783b95e130)]
    fn rust_7416a5783b95e130(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7416a5783b95e130"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7416a5783b95e130(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7416A5783B95E130,
        GROUP_NAME,
        "count_rust_post_update_update_d_7416a5783b95e130"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7416a5783b95e130)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7416a5783b95e130)]
    fn reference_7416a5783b95e130(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7416a5783b95e130"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6227238134f97b89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6227238134F97B89,
        GROUP_NAME,
        "count_pcre_send_plugin_enigmaimport_plu_6227238134f97b89"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6227238134f97b89)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6227238134f97b89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6227238134f97b89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6227238134f97b89)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6227238134f97b89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6227238134f97b89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6227238134f97b89)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6227238134f97b89)]
    #[bench::space_run(args = (8usize), setup = setup_native_6227238134f97b89)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6227238134f97b89)]
    #[bench::alternating(args = (10usize), setup = setup_native_6227238134f97b89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6227238134f97b89)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6227238134f97b89)]
    fn native_6227238134f97b89(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6227238134f97b89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6227238134f97b89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6227238134F97B89,
        GROUP_NAME,
        "count_rust_send_plugin_enigmaimport_plu_6227238134f97b89"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6227238134f97b89)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6227238134f97b89)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6227238134f97b89)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6227238134f97b89)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6227238134f97b89)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6227238134f97b89)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6227238134f97b89)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6227238134f97b89)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6227238134f97b89)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6227238134f97b89)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6227238134f97b89)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6227238134f97b89)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6227238134f97b89)]
    fn rust_6227238134f97b89(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6227238134f97b89"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6227238134f97b89(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6227238134F97B89,
        GROUP_NAME,
        "count_rust_send_plugin_enigmaimport_plu_6227238134f97b89"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6227238134f97b89)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6227238134f97b89)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6227238134f97b89)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6227238134f97b89)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6227238134f97b89)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6227238134f97b89)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6227238134f97b89)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6227238134f97b89)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6227238134f97b89)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6227238134f97b89)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6227238134f97b89)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6227238134f97b89)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6227238134f97b89)]
    fn reference_6227238134f97b89(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6227238134f97b89"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_50f8b962fbb0ef7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_50F8B962FBB0EF7A,
        GROUP_NAME,
        "count_rust_location_uri_s_50f8b962fbb0ef7a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_50f8b962fbb0ef7a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_50f8b962fbb0ef7a)]
    fn rust_50f8b962fbb0ef7a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_50f8b962fbb0ef7a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_50f8b962fbb0ef7a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_50F8B962FBB0EF7A,
        GROUP_NAME,
        "count_rust_location_uri_s_50f8b962fbb0ef7a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_50f8b962fbb0ef7a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_50f8b962fbb0ef7a)]
    fn reference_50f8b962fbb0ef7a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_50f8b962fbb0ef7a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d543728f09d15b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D543728F09D15B2,
        GROUP_NAME,
        "count_pcre_create_alter_s_view_8d543728f09d15b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d543728f09d15b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d543728f09d15b2)]
    fn native_8d543728f09d15b2(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d543728f09d15b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8d543728f09d15b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8D543728F09D15B2,
        GROUP_NAME,
        "count_rust_create_alter_s_view_8d543728f09d15b2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8d543728f09d15b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8d543728f09d15b2)]
    fn rust_8d543728f09d15b2(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8d543728f09d15b2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8d543728f09d15b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8D543728F09D15B2,
        GROUP_NAME,
        "count_rust_create_alter_s_view_8d543728f09d15b2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8d543728f09d15b2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8d543728f09d15b2)]
    fn reference_8d543728f09d15b2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8d543728f09d15b2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0364ead836d8e9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0364EAD836D8E9D,
        GROUP_NAME,
        "count_rust_location_uri_c0364ead836d8e9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0364ead836d8e9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0364ead836d8e9d)]
    fn rust_c0364ead836d8e9d(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0364ead836d8e9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0364ead836d8e9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0364EAD836D8E9D,
        GROUP_NAME,
        "count_rust_location_uri_c0364ead836d8e9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0364ead836d8e9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0364ead836d8e9d)]
    fn reference_c0364ead836d8e9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0364ead836d8e9d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e778ff1470092dcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E778FF1470092DCF,
        GROUP_NAME,
        "count_pcre_bpod_player_fm_bmid_e778ff1470092dcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::space_run(args = (8usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::alternating(args = (10usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e778ff1470092dcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e778ff1470092dcf)]
    fn native_e778ff1470092dcf(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e778ff1470092dcf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e778ff1470092dcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E778FF1470092DCF,
        GROUP_NAME,
        "count_rust_bpod_player_fm_bmid_e778ff1470092dcf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e778ff1470092dcf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e778ff1470092dcf)]
    fn rust_e778ff1470092dcf(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e778ff1470092dcf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e778ff1470092dcf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E778FF1470092DCF,
        GROUP_NAME,
        "count_rust_bpod_player_fm_bmid_e778ff1470092dcf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e778ff1470092dcf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e778ff1470092dcf)]
    fn reference_e778ff1470092dcf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e778ff1470092dcf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e6e874eb1f2d3046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E6E874EB1F2D3046,
        GROUP_NAME,
        "count_pcre_ibrowser_irapp_d_d_e6e874eb1f2d3046"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::space_run(args = (8usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::alternating(args = (10usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e6e874eb1f2d3046)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e6e874eb1f2d3046)]
    fn native_e6e874eb1f2d3046(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e6e874eb1f2d3046"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6e874eb1f2d3046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6E874EB1F2D3046,
        GROUP_NAME,
        "count_rust_ibrowser_irapp_d_d_e6e874eb1f2d3046"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6e874eb1f2d3046)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6e874eb1f2d3046)]
    fn rust_e6e874eb1f2d3046(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6e874eb1f2d3046"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6e874eb1f2d3046(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6E874EB1F2D3046,
        GROUP_NAME,
        "count_rust_ibrowser_irapp_d_d_e6e874eb1f2d3046"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6e874eb1f2d3046)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6e874eb1f2d3046)]
    fn reference_e6e874eb1f2d3046(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6e874eb1f2d3046"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cd58cc3be9a9e7bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CD58CC3BE9A9E7BF,
        GROUP_NAME,
        "count_pcre_alexamediaplayer_vlc_d_d_cd58cc3be9a9e7bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::space_run(args = (8usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::alternating(args = (10usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cd58cc3be9a9e7bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cd58cc3be9a9e7bf)]
    fn native_cd58cc3be9a9e7bf(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cd58cc3be9a9e7bf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd58cc3be9a9e7bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD58CC3BE9A9E7BF,
        GROUP_NAME,
        "count_rust_alexamediaplayer_vlc_d_d_cd58cc3be9a9e7bf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd58cc3be9a9e7bf)]
    fn rust_cd58cc3be9a9e7bf(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd58cc3be9a9e7bf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd58cc3be9a9e7bf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD58CC3BE9A9E7BF,
        GROUP_NAME,
        "count_rust_alexamediaplayer_vlc_d_d_cd58cc3be9a9e7bf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd58cc3be9a9e7bf)]
    fn reference_cd58cc3be9a9e7bf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd58cc3be9a9e7bf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d73f0dd5b732622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D73F0DD5B732622,
        GROUP_NAME,
        "count_pcre_peapod_liferea_s_s_6d73f0dd5b732622"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d73f0dd5b732622)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d73f0dd5b732622)]
    fn native_6d73f0dd5b732622(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d73f0dd5b732622"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6d73f0dd5b732622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6D73F0DD5B732622,
        GROUP_NAME,
        "count_rust_peapod_liferea_s_s_6d73f0dd5b732622"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6d73f0dd5b732622)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6d73f0dd5b732622)]
    fn rust_6d73f0dd5b732622(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6d73f0dd5b732622"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6d73f0dd5b732622(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6D73F0DD5B732622,
        GROUP_NAME,
        "count_rust_peapod_liferea_s_s_6d73f0dd5b732622"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6d73f0dd5b732622)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6d73f0dd5b732622)]
    fn reference_6d73f0dd5b732622(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6d73f0dd5b732622"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7e8fda2df98d6bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7E8FDA2DF98D6BEC,
        GROUP_NAME,
        "count_pcre_set_enum_7e8fda2df98d6bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::space_run(args = (8usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::alternating(args = (10usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7e8fda2df98d6bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7e8fda2df98d6bec)]
    fn native_7e8fda2df98d6bec(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7e8fda2df98d6bec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7e8fda2df98d6bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7E8FDA2DF98D6BEC,
        GROUP_NAME,
        "count_rust_set_enum_7e8fda2df98d6bec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7e8fda2df98d6bec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7e8fda2df98d6bec)]
    fn rust_7e8fda2df98d6bec(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7e8fda2df98d6bec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7e8fda2df98d6bec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7E8FDA2DF98D6BEC,
        GROUP_NAME,
        "count_rust_set_enum_7e8fda2df98d6bec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7e8fda2df98d6bec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7e8fda2df98d6bec)]
    fn reference_7e8fda2df98d6bec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7e8fda2df98d6bec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46bf167f29d2ad6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46BF167F29D2AD6F,
        GROUP_NAME,
        "count_pcre_name_filename_0_9_46bf167f29d2ad6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46bf167f29d2ad6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46bf167f29d2ad6f)]
    fn native_46bf167f29d2ad6f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46bf167f29d2ad6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_46bf167f29d2ad6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_46BF167F29D2AD6F,
        GROUP_NAME,
        "count_rust_name_filename_0_9_46bf167f29d2ad6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_46bf167f29d2ad6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_46bf167f29d2ad6f)]
    fn rust_46bf167f29d2ad6f(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_46bf167f29d2ad6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_46bf167f29d2ad6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_46BF167F29D2AD6F,
        GROUP_NAME,
        "count_rust_name_filename_0_9_46bf167f29d2ad6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_46bf167f29d2ad6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_46bf167f29d2ad6f)]
    fn reference_46bf167f29d2ad6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_46bf167f29d2ad6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b7260b2b6f8a7567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B7260B2B6F8A7567,
        GROUP_NAME,
        "count_pcre_text_application_b7260b2b6f8a7567"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::space_run(args = (8usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::alternating(args = (10usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b7260b2b6f8a7567)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b7260b2b6f8a7567)]
    fn native_b7260b2b6f8a7567(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b7260b2b6f8a7567"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7260b2b6f8a7567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7260B2B6F8A7567,
        GROUP_NAME,
        "count_rust_text_application_b7260b2b6f8a7567"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7260b2b6f8a7567)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7260b2b6f8a7567)]
    fn rust_b7260b2b6f8a7567(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7260b2b6f8a7567"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7260b2b6f8a7567(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7260B2B6F8A7567,
        GROUP_NAME,
        "count_rust_text_application_b7260b2b6f8a7567"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7260b2b6f8a7567)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7260b2b6f8a7567)]
    fn reference_b7260b2b6f8a7567(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7260b2b6f8a7567"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe1b289cd734cabb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE1B289CD734CABB,
        GROUP_NAME,
        "count_pcre_http_ftp_ftp_gnome_fe1b289cd734cabb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe1b289cd734cabb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe1b289cd734cabb)]
    fn native_fe1b289cd734cabb(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe1b289cd734cabb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fe1b289cd734cabb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FE1B289CD734CABB,
        GROUP_NAME,
        "count_rust_http_ftp_ftp_gnome_fe1b289cd734cabb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fe1b289cd734cabb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fe1b289cd734cabb)]
    fn rust_fe1b289cd734cabb(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fe1b289cd734cabb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fe1b289cd734cabb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FE1B289CD734CABB,
        GROUP_NAME,
        "count_rust_http_ftp_ftp_gnome_fe1b289cd734cabb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fe1b289cd734cabb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fe1b289cd734cabb)]
    fn reference_fe1b289cd734cabb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fe1b289cd734cabb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_59328fed48f47fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_59328FED48F47FB5,
        GROUP_NAME,
        "count_pcre_http_https_59328fed48f47fb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::space_run(args = (8usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::alternating(args = (10usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_59328fed48f47fb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_59328fed48f47fb5)]
    fn native_59328fed48f47fb5(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_59328fed48f47fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_59328fed48f47fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_59328FED48F47FB5,
        GROUP_NAME,
        "count_rust_http_https_59328fed48f47fb5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_59328fed48f47fb5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_59328fed48f47fb5)]
    fn rust_59328fed48f47fb5(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_59328fed48f47fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_59328fed48f47fb5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_59328FED48F47FB5,
        GROUP_NAME,
        "count_rust_http_https_59328fed48f47fb5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_59328fed48f47fb5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_59328fed48f47fb5)]
    fn reference_59328fed48f47fb5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_59328fed48f47fb5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_930e78151691f58a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_930E78151691F58A,
        GROUP_NAME,
        "count_pcre_viafree_viafree_tvos_a_930e78151691f58a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_930e78151691f58a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_930e78151691f58a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_930e78151691f58a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_930e78151691f58a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_930e78151691f58a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_930e78151691f58a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_930e78151691f58a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_930e78151691f58a)]
    #[bench::space_run(args = (8usize), setup = setup_native_930e78151691f58a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_930e78151691f58a)]
    #[bench::alternating(args = (10usize), setup = setup_native_930e78151691f58a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_930e78151691f58a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_930e78151691f58a)]
    fn native_930e78151691f58a(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_930e78151691f58a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_930e78151691f58a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_930E78151691F58A,
        GROUP_NAME,
        "count_rust_viafree_viafree_tvos_a_930e78151691f58a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_930e78151691f58a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_930e78151691f58a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_930e78151691f58a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_930e78151691f58a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_930e78151691f58a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_930e78151691f58a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_930e78151691f58a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_930e78151691f58a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_930e78151691f58a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_930e78151691f58a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_930e78151691f58a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_930e78151691f58a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_930e78151691f58a)]
    fn rust_930e78151691f58a(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_930e78151691f58a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_930e78151691f58a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_930E78151691F58A,
        GROUP_NAME,
        "count_rust_viafree_viafree_tvos_a_930e78151691f58a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_930e78151691f58a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_930e78151691f58a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_930e78151691f58a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_930e78151691f58a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_930e78151691f58a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_930e78151691f58a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_930e78151691f58a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_930e78151691f58a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_930e78151691f58a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_930e78151691f58a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_930e78151691f58a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_930e78151691f58a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_930e78151691f58a)]
    fn reference_930e78151691f58a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_930e78151691f58a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b2749b7a086daae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B2749B7A086DAAE,
        GROUP_NAME,
        "count_pcre_drop_set_reset_s_8b2749b7a086daae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b2749b7a086daae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b2749b7a086daae)]
    fn native_8b2749b7a086daae(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b2749b7a086daae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b2749b7a086daae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B2749B7A086DAAE,
        GROUP_NAME,
        "count_rust_drop_set_reset_s_8b2749b7a086daae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b2749b7a086daae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b2749b7a086daae)]
    fn rust_8b2749b7a086daae(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b2749b7a086daae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b2749b7a086daae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B2749B7A086DAAE,
        GROUP_NAME,
        "count_rust_drop_set_reset_s_8b2749b7a086daae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b2749b7a086daae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b2749b7a086daae)]
    fn reference_8b2749b7a086daae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b2749b7a086daae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b2dd75d37a03969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B2DD75D37A03969,
        GROUP_NAME,
        "count_pcre_length_count_value_s_7b2dd75d37a03969"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b2dd75d37a03969)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b2dd75d37a03969)]
    fn native_7b2dd75d37a03969(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b2dd75d37a03969"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b2dd75d37a03969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B2DD75D37A03969,
        GROUP_NAME,
        "count_rust_length_count_value_s_7b2dd75d37a03969"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b2dd75d37a03969)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b2dd75d37a03969)]
    fn rust_7b2dd75d37a03969(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b2dd75d37a03969"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b2dd75d37a03969(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B2DD75D37A03969,
        GROUP_NAME,
        "count_rust_length_count_value_s_7b2dd75d37a03969"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b2dd75d37a03969)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b2dd75d37a03969)]
    fn reference_7b2dd75d37a03969(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b2dd75d37a03969"
        );
        std::hint::black_box(result)
    }
    fn setup_native_379d2ae4119ec8f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_379D2AE4119EC8F4,
        GROUP_NAME,
        "count_pcre_http_https_ftp_379d2ae4119ec8f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::space_run(args = (8usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::alternating(args = (10usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_379d2ae4119ec8f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_379d2ae4119ec8f4)]
    fn native_379d2ae4119ec8f4(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_379d2ae4119ec8f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_379d2ae4119ec8f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_379D2AE4119EC8F4,
        GROUP_NAME,
        "count_rust_http_https_ftp_379d2ae4119ec8f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_379d2ae4119ec8f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_379d2ae4119ec8f4)]
    fn rust_379d2ae4119ec8f4(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_379d2ae4119ec8f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_379d2ae4119ec8f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_379D2AE4119EC8F4,
        GROUP_NAME,
        "count_rust_http_https_ftp_379d2ae4119ec8f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_379d2ae4119ec8f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_379d2ae4119ec8f4)]
    fn reference_379d2ae4119ec8f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_379d2ae4119ec8f4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c55d74a619add052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C55D74A619ADD052,
        GROUP_NAME,
        "count_pcre_lua_perl_python_ruby_c55d74a619add052"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c55d74a619add052)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c55d74a619add052)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c55d74a619add052)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c55d74a619add052)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c55d74a619add052)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c55d74a619add052)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c55d74a619add052)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c55d74a619add052)]
    #[bench::space_run(args = (8usize), setup = setup_native_c55d74a619add052)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c55d74a619add052)]
    #[bench::alternating(args = (10usize), setup = setup_native_c55d74a619add052)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c55d74a619add052)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c55d74a619add052)]
    fn native_c55d74a619add052(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c55d74a619add052"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c55d74a619add052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C55D74A619ADD052,
        GROUP_NAME,
        "count_rust_lua_perl_python_ruby_c55d74a619add052"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c55d74a619add052)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c55d74a619add052)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c55d74a619add052)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c55d74a619add052)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c55d74a619add052)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c55d74a619add052)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c55d74a619add052)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c55d74a619add052)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c55d74a619add052)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c55d74a619add052)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c55d74a619add052)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c55d74a619add052)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c55d74a619add052)]
    fn rust_c55d74a619add052(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c55d74a619add052"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c55d74a619add052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C55D74A619ADD052,
        GROUP_NAME,
        "count_rust_lua_perl_python_ruby_c55d74a619add052"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c55d74a619add052)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c55d74a619add052)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c55d74a619add052)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c55d74a619add052)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c55d74a619add052)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c55d74a619add052)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c55d74a619add052)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c55d74a619add052)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c55d74a619add052)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c55d74a619add052)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c55d74a619add052)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c55d74a619add052)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c55d74a619add052)]
    fn reference_c55d74a619add052(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c55d74a619add052"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d6b813a48dc57d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6B813A48DC57D36,
        GROUP_NAME,
        "count_pcre_a_changelog_history_changes_d6b813a48dc57d36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6b813a48dc57d36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6b813a48dc57d36)]
    fn native_d6b813a48dc57d36(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6b813a48dc57d36"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d6b813a48dc57d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D6B813A48DC57D36,
        GROUP_NAME,
        "count_rust_a_changelog_history_changes_d6b813a48dc57d36"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d6b813a48dc57d36)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d6b813a48dc57d36)]
    fn rust_d6b813a48dc57d36(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d6b813a48dc57d36"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d6b813a48dc57d36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D6B813A48DC57D36,
        GROUP_NAME,
        "count_rust_a_changelog_history_changes_d6b813a48dc57d36"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d6b813a48dc57d36)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d6b813a48dc57d36)]
    fn reference_d6b813a48dc57d36(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d6b813a48dc57d36"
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
                criterion::BenchmarkId::new(NATIVE_0C3183F5904101CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c3183f5904101cb(regime);
                    bencher.iter(|| native_0c3183f5904101cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C3183F5904101CB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c3183f5904101cb(regime);
                    bencher.iter(|| rust_0c3183f5904101cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C3183F5904101CB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c3183f5904101cb(regime);
                    bencher.iter(|| reference_0c3183f5904101cb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1A62EE2B6CF3B76A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1a62ee2b6cf3b76a(regime);
                    bencher.iter(|| native_1a62ee2b6cf3b76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A62EE2B6CF3B76A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a62ee2b6cf3b76a(regime);
                    bencher.iter(|| rust_1a62ee2b6cf3b76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A62EE2B6CF3B76A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a62ee2b6cf3b76a(regime);
                    bencher.iter(|| reference_1a62ee2b6cf3b76a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7F774869969BA4B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7f774869969ba4b0(regime);
                    bencher.iter(|| native_7f774869969ba4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7F774869969BA4B0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7f774869969ba4b0(regime);
                    bencher.iter(|| rust_7f774869969ba4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7F774869969BA4B0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7f774869969ba4b0(regime);
                    bencher.iter(|| reference_7f774869969ba4b0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_659EFA6E5CAA897C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_659efa6e5caa897c(regime);
                    bencher.iter(|| native_659efa6e5caa897c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_659EFA6E5CAA897C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_659efa6e5caa897c(regime);
                    bencher.iter(|| rust_659efa6e5caa897c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_659EFA6E5CAA897C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_659efa6e5caa897c(regime);
                    bencher.iter(|| reference_659efa6e5caa897c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0809DDF24A8146E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0809ddf24a8146e(regime);
                    bencher.iter(|| native_e0809ddf24a8146e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0809DDF24A8146E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0809ddf24a8146e(regime);
                    bencher.iter(|| rust_e0809ddf24a8146e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0809DDF24A8146E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0809ddf24a8146e(regime);
                    bencher.iter(|| reference_e0809ddf24a8146e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAFF5C6AEF8915E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baff5c6aef8915e1(regime);
                    bencher.iter(|| native_baff5c6aef8915e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BAFF5C6AEF8915E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_baff5c6aef8915e1(regime);
                    bencher.iter(|| rust_baff5c6aef8915e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BAFF5C6AEF8915E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_baff5c6aef8915e1(regime);
                    bencher.iter(|| reference_baff5c6aef8915e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_900CD5A628C078F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_900cd5a628c078f0(regime);
                    bencher.iter(|| native_900cd5a628c078f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_900CD5A628C078F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_900cd5a628c078f0(regime);
                    bencher.iter(|| rust_900cd5a628c078f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_900CD5A628C078F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_900cd5a628c078f0(regime);
                    bencher.iter(|| reference_900cd5a628c078f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8BD811303C3716E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8bd811303c3716e3(regime);
                    bencher.iter(|| native_8bd811303c3716e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8BD811303C3716E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8bd811303c3716e3(regime);
                    bencher.iter(|| rust_8bd811303c3716e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8BD811303C3716E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8bd811303c3716e3(regime);
                    bencher.iter(|| reference_8bd811303c3716e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_204A83E63EA1AE6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_204a83e63ea1ae6c(regime);
                    bencher.iter(|| native_204a83e63ea1ae6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_204A83E63EA1AE6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_204a83e63ea1ae6c(regime);
                    bencher.iter(|| rust_204a83e63ea1ae6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_204A83E63EA1AE6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_204a83e63ea1ae6c(regime);
                    bencher.iter(|| reference_204a83e63ea1ae6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E9A14E94CE97D39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e9a14e94ce97d39(regime);
                    bencher.iter(|| rust_7e9a14e94ce97d39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E9A14E94CE97D39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e9a14e94ce97d39(regime);
                    bencher.iter(|| reference_7e9a14e94ce97d39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E81997469DBB6F9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e81997469dbb6f9e(regime);
                    bencher.iter(|| native_e81997469dbb6f9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E81997469DBB6F9E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e81997469dbb6f9e(regime);
                    bencher.iter(|| rust_e81997469dbb6f9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E81997469DBB6F9E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e81997469dbb6f9e(regime);
                    bencher.iter(|| reference_e81997469dbb6f9e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B496E608AFBDC58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b496e608afbdc58(regime);
                    bencher.iter(|| native_3b496e608afbdc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B496E608AFBDC58.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b496e608afbdc58(regime);
                    bencher.iter(|| rust_3b496e608afbdc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B496E608AFBDC58.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b496e608afbdc58(regime);
                    bencher.iter(|| reference_3b496e608afbdc58(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7416A5783B95E130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7416a5783b95e130(regime);
                    bencher.iter(|| native_7416a5783b95e130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7416A5783B95E130.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7416a5783b95e130(regime);
                    bencher.iter(|| rust_7416a5783b95e130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7416A5783B95E130.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7416a5783b95e130(regime);
                    bencher.iter(|| reference_7416a5783b95e130(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6227238134F97B89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6227238134f97b89(regime);
                    bencher.iter(|| native_6227238134f97b89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6227238134F97B89.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6227238134f97b89(regime);
                    bencher.iter(|| rust_6227238134f97b89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6227238134F97B89.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6227238134f97b89(regime);
                    bencher.iter(|| reference_6227238134f97b89(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_50F8B962FBB0EF7A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_50f8b962fbb0ef7a(regime);
                    bencher.iter(|| rust_50f8b962fbb0ef7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_50F8B962FBB0EF7A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_50f8b962fbb0ef7a(regime);
                    bencher.iter(|| reference_50f8b962fbb0ef7a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D543728F09D15B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d543728f09d15b2(regime);
                    bencher.iter(|| native_8d543728f09d15b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8D543728F09D15B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8d543728f09d15b2(regime);
                    bencher.iter(|| rust_8d543728f09d15b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8D543728F09D15B2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8d543728f09d15b2(regime);
                    bencher.iter(|| reference_8d543728f09d15b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0364EAD836D8E9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0364ead836d8e9d(regime);
                    bencher.iter(|| rust_c0364ead836d8e9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0364EAD836D8E9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0364ead836d8e9d(regime);
                    bencher.iter(|| reference_c0364ead836d8e9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E778FF1470092DCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e778ff1470092dcf(regime);
                    bencher.iter(|| native_e778ff1470092dcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E778FF1470092DCF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e778ff1470092dcf(regime);
                    bencher.iter(|| rust_e778ff1470092dcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E778FF1470092DCF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e778ff1470092dcf(regime);
                    bencher.iter(|| reference_e778ff1470092dcf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E6E874EB1F2D3046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e6e874eb1f2d3046(regime);
                    bencher.iter(|| native_e6e874eb1f2d3046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6E874EB1F2D3046.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6e874eb1f2d3046(regime);
                    bencher.iter(|| rust_e6e874eb1f2d3046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6E874EB1F2D3046.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6e874eb1f2d3046(regime);
                    bencher.iter(|| reference_e6e874eb1f2d3046(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CD58CC3BE9A9E7BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cd58cc3be9a9e7bf(regime);
                    bencher.iter(|| native_cd58cc3be9a9e7bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD58CC3BE9A9E7BF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd58cc3be9a9e7bf(regime);
                    bencher.iter(|| rust_cd58cc3be9a9e7bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD58CC3BE9A9E7BF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd58cc3be9a9e7bf(regime);
                    bencher.iter(|| reference_cd58cc3be9a9e7bf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D73F0DD5B732622.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d73f0dd5b732622(regime);
                    bencher.iter(|| native_6d73f0dd5b732622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6D73F0DD5B732622.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6d73f0dd5b732622(regime);
                    bencher.iter(|| rust_6d73f0dd5b732622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6D73F0DD5B732622.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6d73f0dd5b732622(regime);
                    bencher.iter(|| reference_6d73f0dd5b732622(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7E8FDA2DF98D6BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7e8fda2df98d6bec(regime);
                    bencher.iter(|| native_7e8fda2df98d6bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7E8FDA2DF98D6BEC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7e8fda2df98d6bec(regime);
                    bencher.iter(|| rust_7e8fda2df98d6bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7E8FDA2DF98D6BEC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7e8fda2df98d6bec(regime);
                    bencher.iter(|| reference_7e8fda2df98d6bec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46BF167F29D2AD6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46bf167f29d2ad6f(regime);
                    bencher.iter(|| native_46bf167f29d2ad6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_46BF167F29D2AD6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_46bf167f29d2ad6f(regime);
                    bencher.iter(|| rust_46bf167f29d2ad6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_46BF167F29D2AD6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_46bf167f29d2ad6f(regime);
                    bencher.iter(|| reference_46bf167f29d2ad6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B7260B2B6F8A7567.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b7260b2b6f8a7567(regime);
                    bencher.iter(|| native_b7260b2b6f8a7567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7260B2B6F8A7567.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7260b2b6f8a7567(regime);
                    bencher.iter(|| rust_b7260b2b6f8a7567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7260B2B6F8A7567.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7260b2b6f8a7567(regime);
                    bencher.iter(|| reference_b7260b2b6f8a7567(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE1B289CD734CABB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe1b289cd734cabb(regime);
                    bencher.iter(|| native_fe1b289cd734cabb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FE1B289CD734CABB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fe1b289cd734cabb(regime);
                    bencher.iter(|| rust_fe1b289cd734cabb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FE1B289CD734CABB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fe1b289cd734cabb(regime);
                    bencher.iter(|| reference_fe1b289cd734cabb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_59328FED48F47FB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_59328fed48f47fb5(regime);
                    bencher.iter(|| native_59328fed48f47fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_59328FED48F47FB5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_59328fed48f47fb5(regime);
                    bencher.iter(|| rust_59328fed48f47fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_59328FED48F47FB5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_59328fed48f47fb5(regime);
                    bencher.iter(|| reference_59328fed48f47fb5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_930E78151691F58A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_930e78151691f58a(regime);
                    bencher.iter(|| native_930e78151691f58a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_930E78151691F58A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_930e78151691f58a(regime);
                    bencher.iter(|| rust_930e78151691f58a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_930E78151691F58A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_930e78151691f58a(regime);
                    bencher.iter(|| reference_930e78151691f58a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B2749B7A086DAAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b2749b7a086daae(regime);
                    bencher.iter(|| native_8b2749b7a086daae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B2749B7A086DAAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b2749b7a086daae(regime);
                    bencher.iter(|| rust_8b2749b7a086daae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B2749B7A086DAAE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b2749b7a086daae(regime);
                    bencher.iter(|| reference_8b2749b7a086daae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B2DD75D37A03969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b2dd75d37a03969(regime);
                    bencher.iter(|| native_7b2dd75d37a03969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B2DD75D37A03969.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b2dd75d37a03969(regime);
                    bencher.iter(|| rust_7b2dd75d37a03969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B2DD75D37A03969.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b2dd75d37a03969(regime);
                    bencher.iter(|| reference_7b2dd75d37a03969(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_379D2AE4119EC8F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_379d2ae4119ec8f4(regime);
                    bencher.iter(|| native_379d2ae4119ec8f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_379D2AE4119EC8F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_379d2ae4119ec8f4(regime);
                    bencher.iter(|| rust_379d2ae4119ec8f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_379D2AE4119EC8F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_379d2ae4119ec8f4(regime);
                    bencher.iter(|| reference_379d2ae4119ec8f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C55D74A619ADD052.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c55d74a619add052(regime);
                    bencher.iter(|| native_c55d74a619add052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C55D74A619ADD052.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c55d74a619add052(regime);
                    bencher.iter(|| rust_c55d74a619add052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C55D74A619ADD052.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c55d74a619add052(regime);
                    bencher.iter(|| reference_c55d74a619add052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D6B813A48DC57D36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6b813a48dc57d36(regime);
                    bencher.iter(|| native_d6b813a48dc57d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D6B813A48DC57D36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d6b813a48dc57d36(regime);
                    bencher.iter(|| rust_d6b813a48dc57d36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D6B813A48DC57D36.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d6b813a48dc57d36(regime);
                    bencher.iter(|| reference_d6b813a48dc57d36(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0C3183F5904101CB , RUST_0C3183F5904101CB , REFERENCE_0C3183F5904101CB , NATIVE_1A62EE2B6CF3B76A , RUST_1A62EE2B6CF3B76A , REFERENCE_1A62EE2B6CF3B76A , NATIVE_7F774869969BA4B0 , RUST_7F774869969BA4B0 , REFERENCE_7F774869969BA4B0 , NATIVE_659EFA6E5CAA897C , RUST_659EFA6E5CAA897C , REFERENCE_659EFA6E5CAA897C , NATIVE_E0809DDF24A8146E , RUST_E0809DDF24A8146E , REFERENCE_E0809DDF24A8146E , NATIVE_BAFF5C6AEF8915E1 , RUST_BAFF5C6AEF8915E1 , REFERENCE_BAFF5C6AEF8915E1 , NATIVE_900CD5A628C078F0 , RUST_900CD5A628C078F0 , REFERENCE_900CD5A628C078F0 , NATIVE_8BD811303C3716E3 , RUST_8BD811303C3716E3 , REFERENCE_8BD811303C3716E3 , NATIVE_204A83E63EA1AE6C , RUST_204A83E63EA1AE6C , REFERENCE_204A83E63EA1AE6C , RUST_7E9A14E94CE97D39 , REFERENCE_7E9A14E94CE97D39 , NATIVE_E81997469DBB6F9E , RUST_E81997469DBB6F9E , REFERENCE_E81997469DBB6F9E , NATIVE_3B496E608AFBDC58 , RUST_3B496E608AFBDC58 , REFERENCE_3B496E608AFBDC58 , NATIVE_7416A5783B95E130 , RUST_7416A5783B95E130 , REFERENCE_7416A5783B95E130 , NATIVE_6227238134F97B89 , RUST_6227238134F97B89 , REFERENCE_6227238134F97B89 , RUST_50F8B962FBB0EF7A , REFERENCE_50F8B962FBB0EF7A , NATIVE_8D543728F09D15B2 , RUST_8D543728F09D15B2 , REFERENCE_8D543728F09D15B2 , RUST_C0364EAD836D8E9D , REFERENCE_C0364EAD836D8E9D , NATIVE_E778FF1470092DCF , RUST_E778FF1470092DCF , REFERENCE_E778FF1470092DCF , NATIVE_E6E874EB1F2D3046 , RUST_E6E874EB1F2D3046 , REFERENCE_E6E874EB1F2D3046 , NATIVE_CD58CC3BE9A9E7BF , RUST_CD58CC3BE9A9E7BF , REFERENCE_CD58CC3BE9A9E7BF , NATIVE_6D73F0DD5B732622 , RUST_6D73F0DD5B732622 , REFERENCE_6D73F0DD5B732622 , NATIVE_7E8FDA2DF98D6BEC , RUST_7E8FDA2DF98D6BEC , REFERENCE_7E8FDA2DF98D6BEC , NATIVE_46BF167F29D2AD6F , RUST_46BF167F29D2AD6F , REFERENCE_46BF167F29D2AD6F , NATIVE_B7260B2B6F8A7567 , RUST_B7260B2B6F8A7567 , REFERENCE_B7260B2B6F8A7567 , NATIVE_FE1B289CD734CABB , RUST_FE1B289CD734CABB , REFERENCE_FE1B289CD734CABB , NATIVE_59328FED48F47FB5 , RUST_59328FED48F47FB5 , REFERENCE_59328FED48F47FB5 , NATIVE_930E78151691F58A , RUST_930E78151691F58A , REFERENCE_930E78151691F58A , NATIVE_8B2749B7A086DAAE , RUST_8B2749B7A086DAAE , REFERENCE_8B2749B7A086DAAE , NATIVE_7B2DD75D37A03969 , RUST_7B2DD75D37A03969 , REFERENCE_7B2DD75D37A03969 , NATIVE_379D2AE4119EC8F4 , RUST_379D2AE4119EC8F4 , REFERENCE_379D2AE4119EC8F4 , NATIVE_C55D74A619ADD052 , RUST_C55D74A619ADD052 , REFERENCE_C55D74A619ADD052 , NATIVE_D6B813A48DC57D36 , RUST_D6B813A48DC57D36 , REFERENCE_D6B813A48DC57D36] , } , } ,);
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
