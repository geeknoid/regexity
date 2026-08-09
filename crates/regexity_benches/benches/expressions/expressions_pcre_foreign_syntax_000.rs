//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_foreign_syntax_000";
regexity::regex!(
    Native2,
    " ([\\w\\-]+) OBJECT IDENTIFIER *::= *{([^}]+)}",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, " = {loss=>['S'],rtt=>['S']", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    " [#]! [^\\015\\012]+ [\\015\\012]+ ",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, " [[] ( [^]]+ ) []] ", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    " \\A [[] \\s* ( [-+]? \\d+ ) \\s* []] ",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    " \\G ( [{] [^}]+ [}] | [[] [^]] []] ) ",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, " \\\\ [[] .*? []] ", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native12, "!3m1!1s0x(\\h{16}):0x(\\h{16})", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "%%Parent{\"([^\"]+)\"}", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "%@\\sPage\\sLanguage=.Jscript.%><%eval\\(Request\\.Item\\[.{,100}unsafe",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native17, "((\\015\\012)|(\\015)|(\\012))", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "((\\015\\012)|(\\015)|(\\012)){3,}",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native20, "(.+)(https?\\Z)", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "(.{,8})((git[-a-z]+|scalar)\\[(\\d)*\\])",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(<[^\\n<\\|>]+>|<[^\\n<\\>]+>)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(<\\s*/\\s*plist\\s*>\\s*)(.*?)\\Z",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "(?:%25|%)(?:%7B|{)", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "(?:[._-]?(?i:alpha|beta|pre|rc)\\.?\\d{,2})",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?:\\(\\.:format\\)+|\\.:format|/)\\Z",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?:\\A|[^\\p{L}]+)todo([^\\p{L}]+(.*)|\\Z)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?:\\A|[^\\p{L}]+)fixme([^\\p{L}]+(.*)|\\Z)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "(?:\\015+)?\\012", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?:\\033\\[(?:(?:\\d+;)*\\d*)?m)*",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "(?:\\015{1,2}\\012|\\015|\\012)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 88usize,
        id: "19b4dac24f6740e4",
        pattern: " # Query start Query end (always ",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/axt.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 33: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n     # Query start Query end (always \n                             ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 107usize,
        id: "dd10babffed301ef",
        pattern: " (?:/\\S+/)? perl \\b (.",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/ExtUtils/Helpers/Unix.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 22: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n     (?:/\\S+/)? perl \\b (.\n                        ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 126usize,
        id: "fe5fad83cca7c613",
        pattern: " ([\\w\\-]+) OBJECT IDENTIFIER *::= *{([^}]+)}",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/SNMP_util.pm",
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
            "regex parse error:\n     ([\\w\\-]+) OBJECT IDENTIFIER *::= *{([^}]+)}\n                                        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 139usize,
        id: "570049d0f2f73906",
        pattern: " = {loss=>['S'],rtt=>['S']",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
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
            "regex parse error:\n     = {loss=>['S'],rtt=>['S']\n        ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 152usize,
        id: "df3d72c36827658b",
        pattern: " [#]! [^\\015\\012]+ [\\015\\012]+ ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/CodeLayout/RequireTidyCode.pm",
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
            "regex parse error:\n     [#]! [^\\015\\012]+ [\\015\\012]+ \n            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 159usize,
        id: "212f4463ebcd51e0",
        pattern: " [[] ( [^]]+ ) []] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitEvilVariables.pm",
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
            "regex parse error:\n     [[] ( [^]]+ ) []] \n      ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 189usize,
        id: "86b50371da66f9af",
        pattern: " \\A [[] \\s* ( [-+]? \\d+ ) \\s* []] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
            "regex parse error:\n     \\A [[] \\s* ( [-+]? \\d+ ) \\s* []] \n         ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 207usize,
        id: "27a558f3164b7124",
        pattern: " \\G ( [{] [^}]+ [}] | [[] [^]] []] ) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
            "regex parse error:\n     \\G ( [{] [^}]+ [}] | [[] [^]] []] ) \n     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 209usize,
        id: "e4a640040e3d6f14",
        pattern: " \\\\ [[] .*? []] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Subroutines/ProhibitManyArgs.pm",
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
            "regex parse error:\n     \\\\ [[] .*? []] \n         ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 226usize,
        id: "765f1e4f0883cc89",
        pattern: " critic \\s* (?:qw)? [([\"'] ([\\s\\w:,]",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Annotation.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 36: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n     critic \\s* (?:qw)? [([\"'] ([\\s\\w:,]\n                        ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 229usize,
        id: "6ec04a3275c30bb2",
        pattern: " from an mbox (or other mail file",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/mboxget",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 33: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n     from an mbox (or other mail file\n                  ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 146usize,
        id: "e10941ede5fa96a9",
        pattern: " IO::Socket::INET->new(PeerHost ",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsimport.perl",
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
            "regex parse error:\n     IO::Socket::INET->new(PeerHost \n                          ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 254usize,
        id: "9a508b0d3bbd08d0",
        pattern: "!3m1!1s0x(\\h{16}):0x(\\h{16})",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/onebox/engine/google_maps_onebox.rb",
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
            "regex parse error:\n    !3m1!1s0x(\\h{16}):0x(\\h{16})\n              ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 346usize,
        id: "2960bba886d20e03",
        pattern: "%%Parent{\"([^\"]+)\"}",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Intl/Data/Util/LocaleScanner.php",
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
            "regex parse error:\n    %%Parent{\"([^\"]+)\"}\n             ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 384usize,
        id: "3dff4667ce2013d7",
        pattern: "%@\\sPage\\sLanguage=.Jscript.%><%eval\\(Request\\.Item\\[.{,100}unsafe",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_webshell_chinachopper.yar",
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
            "regex parse error:\n    %@\\sPage\\sLanguage=.Jscript.%><%eval\\(Request\\.Item\\[.{,100}unsafe\n                                                           ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 542usize,
        id: "0969f7be4022a551",
        pattern: "((<|<=|>=|>|!=|==)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Validator.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 20: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ((<|<=|>=|>|!=|==)\\s\n    ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 553usize,
        id: "25a75994f5a49e5a",
        pattern: "((?:SELECT|SHOW|UPDATE|INSERT|DELETE|CREATE|ALTER|DROP)\\b.",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_sql_linter.pl",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 58: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ((?:SELECT|SHOW|UPDATE|INSERT|DELETE|CREATE|ALTER|DROP)\\b.\n    ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 591usize,
        id: "6540ee5aaba2a6b1",
        pattern: "((\\015\\012)|(\\015)|(\\012))",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Core.php",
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
            "regex parse error:\n    ((\\015\\012)|(\\015)|(\\012))\n      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 592usize,
        id: "2bb27a6a1d6efaf4",
        pattern: "((\\015\\012)|(\\015)|(\\012)){3,}",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Html/Generator.php",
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
            "regex parse error:\n    ((\\015\\012)|(\\015)|(\\012)){3,}\n      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 624usize,
        id: "16665e6a4cb4d459",
        pattern: "(-?\\d+|-?\\d+\\.\\d+)\\s+(.",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/freqdiff",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 23: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (-?\\d+|-?\\d+\\.\\d+)\\s+(.\n                         ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 702usize,
        id: "c15b551dc0672314",
        pattern: "(.+)(https?\\Z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/mastodon/mastodon/blob/d79f2c5a709e6cff12ed65452fa1526dacb1dacd/app/lib/extractor.rb",
        dialect: "pcre",
        native: Some(native_count_20),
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
            "regex parse error:\n    (.+)(https?\\Z)\n               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 733usize,
        id: "42fb34c273eb35f3",
        pattern: "(.{,8})((git[-a-z]+|scalar)\\[(\\d)*\\])",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/Documentation/lint-gitlink.perl",
        dialect: "pcre",
        native: Some(native_count_21),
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
            "regex parse error:\n    (.{,8})((git[-a-z]+|scalar)\\[(\\d)*\\])\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 786usize,
        id: "b1144f0c979c25bc",
        pattern: "(<[^\\n<\\|>]+>|<[^\\n<\\>]+>)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/plugins/chat/lib/chat/slack_compatibility.rb",
        dialect: "pcre",
        native: Some(native_count_22),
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
            "regex parse error:\n    (<[^\\n<\\|>]+>|<[^\\n<\\>]+>)\n                        ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 789usize,
        id: "6f0660924cf84501",
        pattern: "(<\\s*/\\s*plist\\s*>\\s*)(.*?)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/system_command.rb",
        dialect: "pcre",
        native: Some(native_count_23),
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
            "regex parse error:\n    (<\\s*/\\s*plist\\s*>\\s*)(.*?)\\Z\n                               ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 843usize,
        id: "78dfefcd8e35b1ed",
        pattern: "(?:%25|%)(?:%7B|{)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Spring4Shell/Spring4Shell.rules",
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
            "regex parse error:\n    (?:%25|%)(?:%7B|{)\n                    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 931usize,
        id: "31feafe19037d8ec",
        pattern: "(?:[._-]?(?i:alpha|beta|pre|rc)\\.?\\d{,2})",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
            "regex parse error:\n    (?:[._-]?(?i:alpha|beta|pre|rc)\\.?\\d{,2})\n                                         ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 958usize,
        id: "57f5a35c32ec8852",
        pattern: "(?:\\(\\.:format\\)+|\\.:format|/)\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/routing/mapper.rb",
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
            "regex parse error:\n    (?:\\(\\.:format\\)+|\\.:format|/)\\Z\n                                  ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 987usize,
        id: "056fe53adc4e06cc",
        pattern: "(?:\\A|[^\\p{L}]+)todo([^\\p{L}]+(.*)|\\Z)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Generic/Sniffs/Commenting/TodoSniff.php",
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
            "regex parse error:\n    (?:\\A|[^\\p{L}]+)todo([^\\p{L}]+(.*)|\\Z)\n                                       ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 986usize,
        id: "43b44fe98a464beb",
        pattern: "(?:\\A|[^\\p{L}]+)fixme([^\\p{L}]+(.*)|\\Z)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Generic/Sniffs/Commenting/FixmeSniff.php",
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
            "regex parse error:\n    (?:\\A|[^\\p{L}]+)fixme([^\\p{L}]+(.*)|\\Z)\n                                        ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 974usize,
        id: "6528aef8de425cfa",
        pattern: "(?:\\015+)?\\012",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/MIME.pm",
        dialect: "pcre",
        native: Some(native_count_29),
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
            "regex parse error:\n    (?:\\015+)?\\012\n       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 976usize,
        id: "4eb9f15804adec0c",
        pattern: "(?:\\033\\[(?:(?:\\d+;)*\\d*)?m)*",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Log.pm",
        dialect: "pcre",
        native: Some(native_count_30),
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
            "regex parse error:\n    (?:\\033\\[(?:(?:\\d+;)*\\d*)?m)*\n       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 975usize,
        id: "a98d46789a423cbe",
        pattern: "(?:\\015{1,2}\\012|\\015|\\012)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
        dialect: "pcre",
        native: Some(native_count_31),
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
            "regex parse error:\n    (?:\\015{1,2}\\012|\\015|\\012)\n       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_fe5fad83cca7c613(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE5FAD83CCA7C613,
        GROUP_NAME,
        "count_pcre_w_object_identifier_fe5fad83cca7c613"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe5fad83cca7c613)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe5fad83cca7c613)]
    fn native_fe5fad83cca7c613(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe5fad83cca7c613"
        );
        std::hint::black_box(result)
    }
    fn setup_native_570049d0f2f73906(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_570049D0F2F73906,
        GROUP_NAME,
        "count_pcre_loss_s_rtt_s_570049d0f2f73906"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_570049d0f2f73906)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_570049d0f2f73906)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_570049d0f2f73906)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_570049d0f2f73906)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_570049d0f2f73906)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_570049d0f2f73906)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_570049d0f2f73906)]
    #[bench::zero_run(args = (7usize), setup = setup_native_570049d0f2f73906)]
    #[bench::space_run(args = (8usize), setup = setup_native_570049d0f2f73906)]
    #[bench::newline_run(args = (9usize), setup = setup_native_570049d0f2f73906)]
    #[bench::alternating(args = (10usize), setup = setup_native_570049d0f2f73906)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_570049d0f2f73906)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_570049d0f2f73906)]
    fn native_570049d0f2f73906(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_570049d0f2f73906"
        );
        std::hint::black_box(result)
    }
    fn setup_native_df3d72c36827658b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DF3D72C36827658B,
        GROUP_NAME,
        "count_pcre_015_012_015_012_df3d72c36827658b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_df3d72c36827658b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_df3d72c36827658b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_df3d72c36827658b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_df3d72c36827658b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_df3d72c36827658b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_df3d72c36827658b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_df3d72c36827658b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_df3d72c36827658b)]
    #[bench::space_run(args = (8usize), setup = setup_native_df3d72c36827658b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_df3d72c36827658b)]
    #[bench::alternating(args = (10usize), setup = setup_native_df3d72c36827658b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_df3d72c36827658b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_df3d72c36827658b)]
    fn native_df3d72c36827658b(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_df3d72c36827658b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_212f4463ebcd51e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_212F4463EBCD51E0,
        GROUP_NAME,
        "count_pcre_pattern_212f4463ebcd51e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_212f4463ebcd51e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_212f4463ebcd51e0)]
    fn native_212f4463ebcd51e0(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_212f4463ebcd51e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_86b50371da66f9af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_86B50371DA66F9AF,
        GROUP_NAME,
        "count_pcre_a_s_d_s_86b50371da66f9af"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_86b50371da66f9af)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_86b50371da66f9af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_86b50371da66f9af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_86b50371da66f9af)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_86b50371da66f9af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_86b50371da66f9af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_86b50371da66f9af)]
    #[bench::zero_run(args = (7usize), setup = setup_native_86b50371da66f9af)]
    #[bench::space_run(args = (8usize), setup = setup_native_86b50371da66f9af)]
    #[bench::newline_run(args = (9usize), setup = setup_native_86b50371da66f9af)]
    #[bench::alternating(args = (10usize), setup = setup_native_86b50371da66f9af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_86b50371da66f9af)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_86b50371da66f9af)]
    fn native_86b50371da66f9af(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_86b50371da66f9af"
        );
        std::hint::black_box(result)
    }
    fn setup_native_27a558f3164b7124(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_27A558F3164B7124, GROUP_NAME, "count_pcre_g_27a558f3164b7124")]
    #[bench::empty(args = (0usize), setup = setup_native_27a558f3164b7124)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_27a558f3164b7124)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_27a558f3164b7124)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_27a558f3164b7124)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_27a558f3164b7124)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_27a558f3164b7124)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_27a558f3164b7124)]
    #[bench::zero_run(args = (7usize), setup = setup_native_27a558f3164b7124)]
    #[bench::space_run(args = (8usize), setup = setup_native_27a558f3164b7124)]
    #[bench::newline_run(args = (9usize), setup = setup_native_27a558f3164b7124)]
    #[bench::alternating(args = (10usize), setup = setup_native_27a558f3164b7124)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_27a558f3164b7124)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_27a558f3164b7124)]
    fn native_27a558f3164b7124(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_27a558f3164b7124"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4a640040e3d6f14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4A640040E3D6F14,
        GROUP_NAME,
        "count_pcre_pattern_e4a640040e3d6f14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4a640040e3d6f14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4a640040e3d6f14)]
    fn native_e4a640040e3d6f14(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4a640040e3d6f14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9a508b0d3bbd08d0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9A508B0D3BBD08D0,
        GROUP_NAME,
        "count_pcre_3m1_1s0x_h_16_9a508b0d3bbd08d0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9a508b0d3bbd08d0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9a508b0d3bbd08d0)]
    fn native_9a508b0d3bbd08d0(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9a508b0d3bbd08d0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2960bba886d20e03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2960BBA886D20E03,
        GROUP_NAME,
        "count_pcre_parent_2960bba886d20e03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2960bba886d20e03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2960bba886d20e03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2960bba886d20e03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2960bba886d20e03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2960bba886d20e03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2960bba886d20e03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2960bba886d20e03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2960bba886d20e03)]
    #[bench::space_run(args = (8usize), setup = setup_native_2960bba886d20e03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2960bba886d20e03)]
    #[bench::alternating(args = (10usize), setup = setup_native_2960bba886d20e03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2960bba886d20e03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2960bba886d20e03)]
    fn native_2960bba886d20e03(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2960bba886d20e03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3dff4667ce2013d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3DFF4667CE2013D7,
        GROUP_NAME,
        "count_pcre_spage_slanguage_jscript_eval_3dff4667ce2013d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3dff4667ce2013d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3dff4667ce2013d7)]
    fn native_3dff4667ce2013d7(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3dff4667ce2013d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6540ee5aaba2a6b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6540EE5AABA2A6B1,
        GROUP_NAME,
        "count_pcre_015_012_015_012_6540ee5aaba2a6b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6540ee5aaba2a6b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6540ee5aaba2a6b1)]
    fn native_6540ee5aaba2a6b1(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6540ee5aaba2a6b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bb27a6a1d6efaf4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BB27A6A1D6EFAF4,
        GROUP_NAME,
        "count_pcre_015_012_015_012_2bb27a6a1d6efaf4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bb27a6a1d6efaf4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bb27a6a1d6efaf4)]
    fn native_2bb27a6a1d6efaf4(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bb27a6a1d6efaf4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c15b551dc0672314(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C15B551DC0672314,
        GROUP_NAME,
        "count_pcre_https_z_c15b551dc0672314"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c15b551dc0672314)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c15b551dc0672314)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c15b551dc0672314)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c15b551dc0672314)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c15b551dc0672314)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c15b551dc0672314)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c15b551dc0672314)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c15b551dc0672314)]
    #[bench::space_run(args = (8usize), setup = setup_native_c15b551dc0672314)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c15b551dc0672314)]
    #[bench::alternating(args = (10usize), setup = setup_native_c15b551dc0672314)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c15b551dc0672314)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c15b551dc0672314)]
    fn native_c15b551dc0672314(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c15b551dc0672314"
        );
        std::hint::black_box(result)
    }
    fn setup_native_42fb34c273eb35f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_42FB34C273EB35F3,
        GROUP_NAME,
        "count_pcre_8_git_a_z_42fb34c273eb35f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::space_run(args = (8usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::alternating(args = (10usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_42fb34c273eb35f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_42fb34c273eb35f3)]
    fn native_42fb34c273eb35f3(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_42fb34c273eb35f3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1144f0c979c25bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B1144F0C979C25BC, GROUP_NAME, "count_pcre_n_n_b1144f0c979c25bc")]
    #[bench::empty(args = (0usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1144f0c979c25bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1144f0c979c25bc)]
    fn native_b1144f0c979c25bc(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1144f0c979c25bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f0660924cf84501(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F0660924CF84501,
        GROUP_NAME,
        "count_pcre_s_s_plist_s_6f0660924cf84501"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f0660924cf84501)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f0660924cf84501)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f0660924cf84501)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f0660924cf84501)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f0660924cf84501)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f0660924cf84501)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f0660924cf84501)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f0660924cf84501)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f0660924cf84501)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f0660924cf84501)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f0660924cf84501)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f0660924cf84501)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f0660924cf84501)]
    fn native_6f0660924cf84501(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f0660924cf84501"
        );
        std::hint::black_box(result)
    }
    fn setup_native_78dfefcd8e35b1ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_78DFEFCD8E35B1ED,
        GROUP_NAME,
        "count_pcre_25_7b_78dfefcd8e35b1ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_78dfefcd8e35b1ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_78dfefcd8e35b1ed)]
    fn native_78dfefcd8e35b1ed(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_78dfefcd8e35b1ed"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31feafe19037d8ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31FEAFE19037D8EC,
        GROUP_NAME,
        "count_pcre_i_alpha_beta_pre_31feafe19037d8ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31feafe19037d8ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31feafe19037d8ec)]
    fn native_31feafe19037d8ec(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31feafe19037d8ec"
        );
        std::hint::black_box(result)
    }
    fn setup_native_57f5a35c32ec8852(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_57F5A35C32EC8852,
        GROUP_NAME,
        "count_pcre_format_format_z_57f5a35c32ec8852"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::zero_run(args = (7usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::space_run(args = (8usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::newline_run(args = (9usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::alternating(args = (10usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_57f5a35c32ec8852)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_57f5a35c32ec8852)]
    fn native_57f5a35c32ec8852(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_57f5a35c32ec8852"
        );
        std::hint::black_box(result)
    }
    fn setup_native_056fe53adc4e06cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_056FE53ADC4E06CC,
        GROUP_NAME,
        "count_pcre_a_p_l_todo_056fe53adc4e06cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::space_run(args = (8usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::alternating(args = (10usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_056fe53adc4e06cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_056fe53adc4e06cc)]
    fn native_056fe53adc4e06cc(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_056fe53adc4e06cc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_43b44fe98a464beb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_43B44FE98A464BEB,
        GROUP_NAME,
        "count_pcre_a_p_l_fixme_43b44fe98a464beb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::space_run(args = (8usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::alternating(args = (10usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_43b44fe98a464beb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_43b44fe98a464beb)]
    fn native_43b44fe98a464beb(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_43b44fe98a464beb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6528aef8de425cfa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6528AEF8DE425CFA,
        GROUP_NAME,
        "count_pcre_015_012_6528aef8de425cfa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::space_run(args = (8usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::alternating(args = (10usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6528aef8de425cfa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6528aef8de425cfa)]
    fn native_6528aef8de425cfa(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6528aef8de425cfa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4eb9f15804adec0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4EB9F15804ADEC0C,
        GROUP_NAME,
        "count_pcre_033_d_d_m_4eb9f15804adec0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4eb9f15804adec0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4eb9f15804adec0c)]
    fn native_4eb9f15804adec0c(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4eb9f15804adec0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a98d46789a423cbe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A98D46789A423CBE,
        GROUP_NAME,
        "count_pcre_015_1_2_012_a98d46789a423cbe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::space_run(args = (8usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::alternating(args = (10usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a98d46789a423cbe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a98d46789a423cbe)]
    fn native_a98d46789a423cbe(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a98d46789a423cbe"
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
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE5FAD83CCA7C613.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe5fad83cca7c613(regime);
                    bencher.iter(|| native_fe5fad83cca7c613(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_570049D0F2F73906.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_570049d0f2f73906(regime);
                    bencher.iter(|| native_570049d0f2f73906(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DF3D72C36827658B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_df3d72c36827658b(regime);
                    bencher.iter(|| native_df3d72c36827658b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_212F4463EBCD51E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_212f4463ebcd51e0(regime);
                    bencher.iter(|| native_212f4463ebcd51e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_86B50371DA66F9AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_86b50371da66f9af(regime);
                    bencher.iter(|| native_86b50371da66f9af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_27A558F3164B7124.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_27a558f3164b7124(regime);
                    bencher.iter(|| native_27a558f3164b7124(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4A640040E3D6F14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4a640040e3d6f14(regime);
                    bencher.iter(|| native_e4a640040e3d6f14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9A508B0D3BBD08D0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9a508b0d3bbd08d0(regime);
                    bencher.iter(|| native_9a508b0d3bbd08d0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2960BBA886D20E03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2960bba886d20e03(regime);
                    bencher.iter(|| native_2960bba886d20e03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3DFF4667CE2013D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3dff4667ce2013d7(regime);
                    bencher.iter(|| native_3dff4667ce2013d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6540EE5AABA2A6B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6540ee5aaba2a6b1(regime);
                    bencher.iter(|| native_6540ee5aaba2a6b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BB27A6A1D6EFAF4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bb27a6a1d6efaf4(regime);
                    bencher.iter(|| native_2bb27a6a1d6efaf4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C15B551DC0672314.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c15b551dc0672314(regime);
                    bencher.iter(|| native_c15b551dc0672314(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_42FB34C273EB35F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_42fb34c273eb35f3(regime);
                    bencher.iter(|| native_42fb34c273eb35f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1144F0C979C25BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1144f0c979c25bc(regime);
                    bencher.iter(|| native_b1144f0c979c25bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F0660924CF84501.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f0660924cf84501(regime);
                    bencher.iter(|| native_6f0660924cf84501(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_78DFEFCD8E35B1ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_78dfefcd8e35b1ed(regime);
                    bencher.iter(|| native_78dfefcd8e35b1ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31FEAFE19037D8EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31feafe19037d8ec(regime);
                    bencher.iter(|| native_31feafe19037d8ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_57F5A35C32EC8852.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_57f5a35c32ec8852(regime);
                    bencher.iter(|| native_57f5a35c32ec8852(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_056FE53ADC4E06CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_056fe53adc4e06cc(regime);
                    bencher.iter(|| native_056fe53adc4e06cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_43B44FE98A464BEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_43b44fe98a464beb(regime);
                    bencher.iter(|| native_43b44fe98a464beb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6528AEF8DE425CFA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6528aef8de425cfa(regime);
                    bencher.iter(|| native_6528aef8de425cfa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4EB9F15804ADEC0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4eb9f15804adec0c(regime);
                    bencher.iter(|| native_4eb9f15804adec0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A98D46789A423CBE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a98d46789a423cbe(regime);
                    bencher.iter(|| native_a98d46789a423cbe(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_FE5FAD83CCA7C613 , NATIVE_570049D0F2F73906 , NATIVE_DF3D72C36827658B , NATIVE_212F4463EBCD51E0 , NATIVE_86B50371DA66F9AF , NATIVE_27A558F3164B7124 , NATIVE_E4A640040E3D6F14 , NATIVE_9A508B0D3BBD08D0 , NATIVE_2960BBA886D20E03 , NATIVE_3DFF4667CE2013D7 , NATIVE_6540EE5AABA2A6B1 , NATIVE_2BB27A6A1D6EFAF4 , NATIVE_C15B551DC0672314 , NATIVE_42FB34C273EB35F3 , NATIVE_B1144F0C979C25BC , NATIVE_6F0660924CF84501 , NATIVE_78DFEFCD8E35B1ED , NATIVE_31FEAFE19037D8EC , NATIVE_57F5A35C32EC8852 , NATIVE_056FE53ADC4E06CC , NATIVE_43B44FE98A464BEB , NATIVE_6528AEF8DE425CFA , NATIVE_4EB9F15804ADEC0C , NATIVE_A98D46789A423CBE] , } , } ,);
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
