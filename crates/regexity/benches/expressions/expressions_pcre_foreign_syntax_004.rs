//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_foreign_syntax_004";
regexity::regex!(
    Native0,
    "\\Ahttps://soundcloud\\.com/([a-zA-Z0-9_-]){3,25}/(sets/)?([a-zA-Z0-9_-]){3,255}\\Z",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\\Ahttps://twitter\\.com/[a-zA-Z0-9]+/timelines/\\d+\\Z",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\\Ahttps://sourceforge\\.net/projects/[^/]+/files/latest/download\\Z",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native3,
    "\\Ahttps://gist\\.github\\.com/([a-zA-Z0-9](-?[a-zA-Z0-9]){0,38})/([a-zA-Z0-9]){1,32}(/[a-zA-Z0-9]+)?\\Z",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "\\G ([A-Za-z\\.]+)         ", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "\\G (\\)[\\{\\d+[,\\d+]*\\}]*) ", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "\\G (\\[[A-Za-z\\.]+\\])     ", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "\\G (\\[\\^[A-Za-z\\.]+\\])   ", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "\\G(\\d*)([CDEIJKUVGFB])", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\033\\[([\\d;]+)m", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "\\033\\[[^m]*m", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "\\033]8;[^;]*;[^\\033]*\\033\\\\", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\015{1,2}\\012|[\\012\\015]", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "\\0|(\\r[^\\n])", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native14, "\\[\\S+ (?a:(\\d+))\\](.*)", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "\\\\AppData\\\\Roaming\\\\[0-9]{9,12}\\VMwareCplLauncher\\.exe",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "\\b\\d+\\.\\d+[^.]*\\Z", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native18, "\\n\\s*\\;\\s*\\Z", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native24, "^(.*?)\\s+({{\\w+}}|\\w+)$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^(?P<base>[^[]+)(?P<extra>(\\[.*)|$)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "^([()<>\\@,;:\\\\\".[\\]])\\s*", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "^([^\\s()<>\\@,;:\\\\\".[\\]]+)\\s*",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^([^\\s]+) under development\\R-+\\R",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7239usize,
        id: "d6d8ed4c1d763b53",
        pattern: "\\Ahttps://soundcloud\\.com/([a-zA-Z0-9_-]){3,25}/(sets/)?([a-zA-Z0-9_-]){3,255}\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/soundcloud_tag.rb",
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
            "regex parse error:\n    \\Ahttps://soundcloud\\.com/([a-zA-Z0-9_-]){3,25}/(sets/)?([a-zA-Z0-9_-]){3,255}\\Z\n                                                                                  ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 7242usize,
        id: "20cab1feca7c1c2e",
        pattern: "\\Ahttps://twitter\\.com/[a-zA-Z0-9]+/timelines/\\d+\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/twitter_timeline_tag.rb",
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
            "regex parse error:\n    \\Ahttps://twitter\\.com/[a-zA-Z0-9]+/timelines/\\d+\\Z\n                                                     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 7240usize,
        id: "6f241c8e63c94193",
        pattern: "\\Ahttps://sourceforge\\.net/projects/[^/]+/files/latest/download\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
            "regex parse error:\n    \\Ahttps://sourceforge\\.net/projects/[^/]+/files/latest/download\\Z\n                                                                   ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 7229usize,
        id: "33ccf18e3ea4a548",
        pattern: "\\Ahttps://gist\\.github\\.com/([a-zA-Z0-9](-?[a-zA-Z0-9]){0,38})/([a-zA-Z0-9]){1,32}(/[a-zA-Z0-9]+)?\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/gist_tag.rb",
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
            "regex parse error:\n    \\Ahttps://gist\\.github\\.com/([a-zA-Z0-9](-?[a-zA-Z0-9]){0,38})/([a-zA-Z0-9]){1,32}(/[a-zA-Z0-9]+)?\\Z\n                                                                                                      ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 7279usize,
        id: "83fa2b2d3cf5866a",
        pattern: "\\G ([A-Za-z\\.]+)         ",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_revtrans-motif",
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
            "regex parse error:\n    \\G ([A-Za-z\\.]+)         \n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 7280usize,
        id: "3ce79cff34642244",
        pattern: "\\G (\\)[\\{\\d+[,\\d+]*\\}]*) ",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_revtrans-motif",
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
            "regex parse error:\n    \\G (\\)[\\{\\d+[,\\d+]*\\}]*) \n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 7281usize,
        id: "a833ec9ddc38778e",
        pattern: "\\G (\\[[A-Za-z\\.]+\\])     ",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_revtrans-motif",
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
            "regex parse error:\n    \\G (\\[[A-Za-z\\.]+\\])     \n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7282usize,
        id: "4ffa8dcc81f5e760",
        pattern: "\\G (\\[\\^[A-Za-z\\.]+\\])   ",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_revtrans-motif",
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
            "regex parse error:\n    \\G (\\[\\^[A-Za-z\\.]+\\])   \n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7284usize,
        id: "c23cd4aa5636f3ec",
        pattern: "\\G(\\d*)([CDEIJKUVGFB])",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Seq/EncodedSeq.pm",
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
            "regex parse error:\n    \\G(\\d*)([CDEIJKUVGFB])\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 6910usize,
        id: "8344a53ff9c89b0e",
        pattern: "\\033\\[([\\d;]+)m",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseConsole.php",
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
            "regex parse error:\n    \\033\\[([\\d;]+)m\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 6912usize,
        id: "5dcfae597d6270e8",
        pattern: "\\033\\[[^m]*m",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Helper/Helper.php",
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
            "regex parse error:\n    \\033\\[[^m]*m\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 6913usize,
        id: "a1f176bb4db8b6af",
        pattern: "\\033]8;[^;]*;[^\\033]*\\033\\\\",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Helper/Helper.php",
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
            "regex parse error:\n    \\033]8;[^;]*;[^\\033]*\\033\\\\\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 6909usize,
        id: "8d8a186f2ec0a5ae",
        pattern: "\\015{1,2}\\012|[\\012\\015]",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/CodeLayout/RequireConsistentNewlines.pm",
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
            "regex parse error:\n    \\015{1,2}\\012|[\\012\\015]\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 6915usize,
        id: "8cf4032932fbdc6e",
        pattern: "\\0|(\\r[^\\n])",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
            "regex parse error:\n    \\0|(\\r[^\\n])\n    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 7416usize,
        id: "f347e4ab4dfecb43",
        pattern: "\\[\\S+ (?a:(\\d+))\\](.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/email_in.pl",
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
            "regex parse error:\n    \\[\\S+ (?a:(\\d+))\\](.*)\n            ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 7507usize,
        id: "a48f1eda927d227c",
        pattern: "\\\\AppData\\\\Roaming\\\\[0-9]{9,12}\\VMwareCplLauncher\\.exe",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_PlugX.yar",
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
            "regex parse error:\n    \\\\AppData\\\\Roaming\\\\[0-9]{9,12}\\VMwareCplLauncher\\.exe\n                                   ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 7849usize,
        id: "b953ebf46f12d6b9",
        pattern: "\\b\\d+\\.\\d+[^.]*\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/extend/pathname.rb",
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
            "regex parse error:\n    \\b\\d+\\.\\d+[^.]*\\Z\n                   ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 8028usize,
        id: "cfdab78cb40b5f00",
        pattern: "\\d+:(\\d+)-(\\d+)\\s+([+-]{1})(?:\\s+(\\S+)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/xmfa.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 40: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\d+:(\\d+)-(\\d+)\\s+([+-]{1})(?:\\s+(\\S+)\\s\n                               ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 8093usize,
        id: "53016580c4ebd350",
        pattern: "\\n\\s*\\;\\s*\\Z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/lib/DB.pm",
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
            "regex parse error:\n    \\n\\s*\\;\\s*\\Z\n              ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 8561usize,
        id: "4785903dc22d3518",
        pattern: "]+\t# start (1",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Genewise.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 13: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ]+\t# start (1\n               ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 8562usize,
        id: "a6280348a9e1e1f6",
        pattern: "]+(?:\\.[^.<>\"\\s",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 15: unterminated character class"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ]+(?:\\.[^.<>\"\\s\n           ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 8563usize,
        id: "5a038700f50b5e81",
        pattern: "]+)*(\\s*,[^\\s",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping/probes/WebProxyFilter.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 2: unexpected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ]+)*(\\s*,[^\\s\n      ^\nerror: unopened group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 8755usize,
        id: "33283707ba581ce4",
        pattern: "^(((\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3})|",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 40: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(((\\d{1,3}\\.\\d{1,3}\\.\\d{1,3}\\.\\d{1,3})|\n      ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 8796usize,
        id: "65b608e731649a04",
        pattern: "^((Mon|Tue|Wed|Thu|Fri|Sat|Sun) ",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_oops.c",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 32: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^((Mon|Tue|Wed|Thu|Fri|Sat|Sun) \n     ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 8896usize,
        id: "6d0b88e339430692",
        pattern: "^(.*?)\\s+({{\\w+}}|\\w+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/db/ActiveQuery.php",
        dialect: "pcre",
        native: Some(native_count_24),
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
            "regex parse error:\n    ^(.*?)\\s+({{\\w+}}|\\w+)$\n              ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 9473usize,
        id: "31f5c9b40b7a1cf4",
        pattern: "^(?P<base>[^[]+)(?P<extra>(\\[.*)|$)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/DomCrawler/FormFieldRegistry.php",
        dialect: "pcre",
        native: Some(native_count_25),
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
            "regex parse error:\n    ^(?P<base>[^[]+)(?P<extra>(\\[.*)|$)\n                ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 9620usize,
        id: "8ec3e5588c920a87",
        pattern: "^([()<>\\@,;:\\\\\".[\\]])\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
        dialect: "pcre",
        native: Some(native_count_26),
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
            "regex parse error:\n    ^([()<>\\@,;:\\\\\".[\\]])\\s*\n      ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 9809usize,
        id: "0cf821ebc63ccdfb",
        pattern: "^([^\\s()<>\\@,;:\\\\\".[\\]]+)\\s*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Mail/Address.pm",
        dialect: "pcre",
        native: Some(native_count_27),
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
            "regex parse error:\n    ^([^\\s()<>\\@,;:\\\\\".[\\]]+)\\s*\n      ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 9811usize,
        id: "b40426b65f7d57ed",
        pattern: "^([^\\s]+) under development\\R-+\\R",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/ReleaseController.php",
        dialect: "pcre",
        native: Some(native_count_28),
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
            "regex parse error:\n    ^([^\\s]+) under development\\R-+\\R\n                               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 9912usize,
        id: "0a33ad68a4697437",
        pattern: "^(\\S*)\\s(\\S*)?\\s?-\\s(\\S+)\\s(\\[\\d{1,2}\\/\\S*",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_httpd.c",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 42: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(\\S*)\\s(\\S*)?\\s?-\\s(\\S+)\\s(\\[\\d{1,2}\\/\\S*\n                               ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 9938usize,
        id: "744db200cef07828",
        pattern: "^(\\[\\w{3}\\s\\w{3}\\s{1,2}\\d{1,2}\\s\\d{2}:\\d{2}:\\d{2}\\s",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/mod_httpd.c",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 51: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^(\\[\\w{3}\\s\\w{3}\\s{1,2}\\d{1,2}\\s\\d{2}:\\d{2}:\\d{2}\\s\n     ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 10289usize,
        id: "1b2b6fee302a4ac6",
        pattern: "^)application\\/xhtml\\+xml(,",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 1: unexpected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^)application\\/xhtml\\+xml(,\n     ^\nerror: unopened group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_d6d8ed4c1d763b53(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D6D8ED4C1D763B53,
        GROUP_NAME,
        "count_pcre_ahttps_soundcloud_com_a_d6d8ed4c1d763b53"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::space_run(args = (8usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::alternating(args = (10usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d6d8ed4c1d763b53)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d6d8ed4c1d763b53)]
    fn native_d6d8ed4c1d763b53(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d6d8ed4c1d763b53"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20cab1feca7c1c2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20CAB1FECA7C1C2E,
        GROUP_NAME,
        "count_pcre_ahttps_twitter_com_a_20cab1feca7c1c2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::space_run(args = (8usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::alternating(args = (10usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20cab1feca7c1c2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20cab1feca7c1c2e)]
    fn native_20cab1feca7c1c2e(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20cab1feca7c1c2e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f241c8e63c94193(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F241C8E63C94193,
        GROUP_NAME,
        "count_pcre_ahttps_sourceforge_net_proje_6f241c8e63c94193"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f241c8e63c94193)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f241c8e63c94193)]
    fn native_6f241c8e63c94193(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f241c8e63c94193"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33ccf18e3ea4a548(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33CCF18E3EA4A548,
        GROUP_NAME,
        "count_pcre_ahttps_gist_github_com_33ccf18e3ea4a548"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::space_run(args = (8usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::alternating(args = (10usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33ccf18e3ea4a548)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33ccf18e3ea4a548)]
    fn native_33ccf18e3ea4a548(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33ccf18e3ea4a548"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83fa2b2d3cf5866a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83FA2B2D3CF5866A,
        GROUP_NAME,
        "count_pcre_g_a_za_z_83fa2b2d3cf5866a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::space_run(args = (8usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::alternating(args = (10usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83fa2b2d3cf5866a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83fa2b2d3cf5866a)]
    fn native_83fa2b2d3cf5866a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83fa2b2d3cf5866a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3ce79cff34642244(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3CE79CFF34642244,
        GROUP_NAME,
        "count_pcre_g_d_d_3ce79cff34642244"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3ce79cff34642244)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3ce79cff34642244)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3ce79cff34642244)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3ce79cff34642244)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3ce79cff34642244)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3ce79cff34642244)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3ce79cff34642244)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3ce79cff34642244)]
    #[bench::space_run(args = (8usize), setup = setup_native_3ce79cff34642244)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3ce79cff34642244)]
    #[bench::alternating(args = (10usize), setup = setup_native_3ce79cff34642244)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3ce79cff34642244)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3ce79cff34642244)]
    fn native_3ce79cff34642244(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3ce79cff34642244"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a833ec9ddc38778e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A833EC9DDC38778E,
        GROUP_NAME,
        "count_pcre_g_a_za_z_a833ec9ddc38778e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::space_run(args = (8usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::alternating(args = (10usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a833ec9ddc38778e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a833ec9ddc38778e)]
    fn native_a833ec9ddc38778e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a833ec9ddc38778e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ffa8dcc81f5e760(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FFA8DCC81F5E760,
        GROUP_NAME,
        "count_pcre_g_a_za_z_4ffa8dcc81f5e760"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ffa8dcc81f5e760)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ffa8dcc81f5e760)]
    fn native_4ffa8dcc81f5e760(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ffa8dcc81f5e760"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c23cd4aa5636f3ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C23CD4AA5636F3EC,
        GROUP_NAME,
        "count_pcre_g_d_cdeijkuvgfb_c23cd4aa5636f3ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c23cd4aa5636f3ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c23cd4aa5636f3ec)]
    fn native_c23cd4aa5636f3ec(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c23cd4aa5636f3ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8344a53ff9c89b0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8344A53FF9C89B0E,
        GROUP_NAME,
        "count_pcre_033_d_m_8344a53ff9c89b0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8344a53ff9c89b0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8344a53ff9c89b0e)]
    fn native_8344a53ff9c89b0e(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8344a53ff9c89b0e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5dcfae597d6270e8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5DCFAE597D6270E8,
        GROUP_NAME,
        "count_pcre_033_m_m_5dcfae597d6270e8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::space_run(args = (8usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::alternating(args = (10usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5dcfae597d6270e8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5dcfae597d6270e8)]
    fn native_5dcfae597d6270e8(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5dcfae597d6270e8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a1f176bb4db8b6af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A1F176BB4DB8B6AF,
        GROUP_NAME,
        "count_pcre_033_8_033_033_a1f176bb4db8b6af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::space_run(args = (8usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::alternating(args = (10usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a1f176bb4db8b6af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a1f176bb4db8b6af)]
    fn native_a1f176bb4db8b6af(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a1f176bb4db8b6af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d8a186f2ec0a5ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D8A186F2EC0A5AE,
        GROUP_NAME,
        "count_pcre_015_1_2_012_8d8a186f2ec0a5ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d8a186f2ec0a5ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d8a186f2ec0a5ae)]
    fn native_8d8a186f2ec0a5ae(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d8a186f2ec0a5ae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8cf4032932fbdc6e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8CF4032932FBDC6E,
        GROUP_NAME,
        "count_pcre_0_r_n_8cf4032932fbdc6e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8cf4032932fbdc6e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8cf4032932fbdc6e)]
    fn native_8cf4032932fbdc6e(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8cf4032932fbdc6e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f347e4ab4dfecb43(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F347E4AB4DFECB43,
        GROUP_NAME,
        "count_pcre_s_a_d_f347e4ab4dfecb43"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::space_run(args = (8usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::alternating(args = (10usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f347e4ab4dfecb43)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f347e4ab4dfecb43)]
    fn native_f347e4ab4dfecb43(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f347e4ab4dfecb43"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a48f1eda927d227c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A48F1EDA927D227C,
        GROUP_NAME,
        "count_pcre_appdata_roaming_0_9_a48f1eda927d227c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a48f1eda927d227c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a48f1eda927d227c)]
    fn native_a48f1eda927d227c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a48f1eda927d227c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b953ebf46f12d6b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B953EBF46F12D6B9,
        GROUP_NAME,
        "count_pcre_b_d_d_z_b953ebf46f12d6b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b953ebf46f12d6b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b953ebf46f12d6b9)]
    fn native_b953ebf46f12d6b9(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b953ebf46f12d6b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53016580c4ebd350(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53016580C4EBD350,
        GROUP_NAME,
        "count_pcre_n_s_s_z_53016580c4ebd350"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53016580c4ebd350)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53016580c4ebd350)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53016580c4ebd350)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53016580c4ebd350)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53016580c4ebd350)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53016580c4ebd350)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53016580c4ebd350)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53016580c4ebd350)]
    #[bench::space_run(args = (8usize), setup = setup_native_53016580c4ebd350)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53016580c4ebd350)]
    #[bench::alternating(args = (10usize), setup = setup_native_53016580c4ebd350)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53016580c4ebd350)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53016580c4ebd350)]
    fn native_53016580c4ebd350(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53016580c4ebd350"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6d0b88e339430692(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6D0B88E339430692,
        GROUP_NAME,
        "count_pcre_s_w_w_6d0b88e339430692"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6d0b88e339430692)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6d0b88e339430692)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6d0b88e339430692)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6d0b88e339430692)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6d0b88e339430692)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6d0b88e339430692)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6d0b88e339430692)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6d0b88e339430692)]
    #[bench::space_run(args = (8usize), setup = setup_native_6d0b88e339430692)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6d0b88e339430692)]
    #[bench::alternating(args = (10usize), setup = setup_native_6d0b88e339430692)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6d0b88e339430692)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6d0b88e339430692)]
    fn native_6d0b88e339430692(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6d0b88e339430692"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31f5c9b40b7a1cf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31F5C9B40B7A1CF4,
        GROUP_NAME,
        "count_pcre_p_base_p_extra_31f5c9b40b7a1cf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::space_run(args = (8usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::alternating(args = (10usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31f5c9b40b7a1cf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31f5c9b40b7a1cf4)]
    fn native_31f5c9b40b7a1cf4(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31f5c9b40b7a1cf4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8ec3e5588c920a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8EC3E5588C920A87, GROUP_NAME, "count_pcre_s_8ec3e5588c920a87")]
    #[bench::empty(args = (0usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::space_run(args = (8usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::alternating(args = (10usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8ec3e5588c920a87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8ec3e5588c920a87)]
    fn native_8ec3e5588c920a87(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8ec3e5588c920a87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0cf821ebc63ccdfb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_0CF821EBC63CCDFB, GROUP_NAME, "count_pcre_s_s_0cf821ebc63ccdfb")]
    #[bench::empty(args = (0usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::space_run(args = (8usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::alternating(args = (10usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0cf821ebc63ccdfb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0cf821ebc63ccdfb)]
    fn native_0cf821ebc63ccdfb(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0cf821ebc63ccdfb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b40426b65f7d57ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B40426B65F7D57ED,
        GROUP_NAME,
        "count_pcre_s_under_development_r_b40426b65f7d57ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b40426b65f7d57ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b40426b65f7d57ed)]
    fn native_b40426b65f7d57ed(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b40426b65f7d57ed"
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
                criterion::BenchmarkId::new(NATIVE_D6D8ED4C1D763B53.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d6d8ed4c1d763b53(regime);
                    bencher.iter(|| native_d6d8ed4c1d763b53(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20CAB1FECA7C1C2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20cab1feca7c1c2e(regime);
                    bencher.iter(|| native_20cab1feca7c1c2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F241C8E63C94193.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f241c8e63c94193(regime);
                    bencher.iter(|| native_6f241c8e63c94193(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33CCF18E3EA4A548.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33ccf18e3ea4a548(regime);
                    bencher.iter(|| native_33ccf18e3ea4a548(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83FA2B2D3CF5866A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83fa2b2d3cf5866a(regime);
                    bencher.iter(|| native_83fa2b2d3cf5866a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3CE79CFF34642244.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3ce79cff34642244(regime);
                    bencher.iter(|| native_3ce79cff34642244(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A833EC9DDC38778E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a833ec9ddc38778e(regime);
                    bencher.iter(|| native_a833ec9ddc38778e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FFA8DCC81F5E760.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ffa8dcc81f5e760(regime);
                    bencher.iter(|| native_4ffa8dcc81f5e760(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C23CD4AA5636F3EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c23cd4aa5636f3ec(regime);
                    bencher.iter(|| native_c23cd4aa5636f3ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8344A53FF9C89B0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8344a53ff9c89b0e(regime);
                    bencher.iter(|| native_8344a53ff9c89b0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5DCFAE597D6270E8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5dcfae597d6270e8(regime);
                    bencher.iter(|| native_5dcfae597d6270e8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A1F176BB4DB8B6AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a1f176bb4db8b6af(regime);
                    bencher.iter(|| native_a1f176bb4db8b6af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D8A186F2EC0A5AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d8a186f2ec0a5ae(regime);
                    bencher.iter(|| native_8d8a186f2ec0a5ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8CF4032932FBDC6E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8cf4032932fbdc6e(regime);
                    bencher.iter(|| native_8cf4032932fbdc6e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F347E4AB4DFECB43.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f347e4ab4dfecb43(regime);
                    bencher.iter(|| native_f347e4ab4dfecb43(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A48F1EDA927D227C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a48f1eda927d227c(regime);
                    bencher.iter(|| native_a48f1eda927d227c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B953EBF46F12D6B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b953ebf46f12d6b9(regime);
                    bencher.iter(|| native_b953ebf46f12d6b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53016580C4EBD350.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53016580c4ebd350(regime);
                    bencher.iter(|| native_53016580c4ebd350(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6D0B88E339430692.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6d0b88e339430692(regime);
                    bencher.iter(|| native_6d0b88e339430692(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31F5C9B40B7A1CF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31f5c9b40b7a1cf4(regime);
                    bencher.iter(|| native_31f5c9b40b7a1cf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EC3E5588C920A87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8ec3e5588c920a87(regime);
                    bencher.iter(|| native_8ec3e5588c920a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0CF821EBC63CCDFB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0cf821ebc63ccdfb(regime);
                    bencher.iter(|| native_0cf821ebc63ccdfb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B40426B65F7D57ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b40426b65f7d57ed(regime);
                    bencher.iter(|| native_b40426b65f7d57ed(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_D6D8ED4C1D763B53 , NATIVE_20CAB1FECA7C1C2E , NATIVE_6F241C8E63C94193 , NATIVE_33CCF18E3EA4A548 , NATIVE_83FA2B2D3CF5866A , NATIVE_3CE79CFF34642244 , NATIVE_A833EC9DDC38778E , NATIVE_4FFA8DCC81F5E760 , NATIVE_C23CD4AA5636F3EC , NATIVE_8344A53FF9C89B0E , NATIVE_5DCFAE597D6270E8 , NATIVE_A1F176BB4DB8B6AF , NATIVE_8D8A186F2EC0A5AE , NATIVE_8CF4032932FBDC6E , NATIVE_F347E4AB4DFECB43 , NATIVE_A48F1EDA927D227C , NATIVE_B953EBF46F12D6B9 , NATIVE_53016580C4EBD350 , NATIVE_6D0B88E339430692 , NATIVE_31F5C9B40B7A1CF4 , NATIVE_8EC3E5588C920A87 , NATIVE_0CF821EBC63CCDFB , NATIVE_B40426B65F7D57ED] , } , } ,);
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
