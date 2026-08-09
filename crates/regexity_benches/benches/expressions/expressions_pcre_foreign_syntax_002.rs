//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_foreign_syntax_002";
regexity::regex!(
    Native2,
    "<frame\\s+.*src[\\s]*=[\\'\"]?([^\\'\"\\>]+)",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native8,
    "[(){}[\\]<>.,;:'\"!?+\\-=*\\/\\\\|&%^$#@~`]",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "[*()\\r\\n\\0\\\\]", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "[\\(\\)\\<\\>\\\\.\\[\\]@,;:\"]", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Native11,
    "[\\(\\)\\[\\]\\{\\}\\/\\\\\\,\\;\\:\\=\\*\\'\\`\\<\\>\\^]",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "[\\000-\\010\\013\\014\\016-\\037\\177-\\377]",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "[\\b<](.+@.+)[\\b>]", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Native15, "[\\s\\t\\n\\r\\0\\x0B]", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "[\\t\\n\\r\\0\\x0B:\\/]+\\s*", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "[\\t\\n\\r\\0\\x0B]+\\s*", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "[\\t\\r\\0\\x0B]+\\n", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "[^? \\000-\\037\\177-\\377]+", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "[^\\040\\041\\043-\\133\\135-\\176]",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "[^\\\\]\\${?([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "[a-z]{,10}_x64.sys\\x00hMZ\\x00", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\\#(?:\\h{3}|\\h{4}|\\h{6}|\\h{8})",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "\\#\\# \\s* no \\s+ critic \\s* (?:qw)? [([\"'] ([\\s\\w:,]+) ",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "\\$({?)([a-zA-Z_][a-zA-Z0-9_]*)(}?)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "\\${(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?j}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?n}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?d}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?i}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?:}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?l}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?d}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?a}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?p}?",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "\\${(?<name>[a-zA-Z_.][a-zA-Z0-9_.]*)(:(?<default>[^}]*))?}",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native29,
    "\\*[\\w\\.\\-\\_\\:\\+\\=\\>\\<\\!\\?\\d]+\\*",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native31, "\\.\\.|/\\.|[[\\\\:?*~]|\\@\\{", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3723usize,
        id: "8ad03956efa91163",
        pattern: ":// (this repo required authorization, too...",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Ra.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 45: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    :// (this repo required authorization, too...\n        ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 3736usize,
        id: "5f9b7a162357a581",
        pattern: ":](?<remote_repository>[^",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap_constants.rb",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 25: unterminated character class"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    :](?<remote_repository>[^\n                           ^^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 4394usize,
        id: "ec78e34b5130aa7f",
        pattern: "<frame\\s+.*src[\\s]*=[\\'\"]?([^\\'\"\\>]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
            "regex parse error:\n    <frame\\s+.*src[\\s]*=[\\'\"]?([^\\'\"\\>]+)\n                                    ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 4504usize,
        id: "f79e68eaa9f60030",
        pattern: "=head[1-6]\\s+(.",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installhtml",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 15: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    =head[1-6]\\s+(.\n                 ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 4517usize,
        id: "1dd4d5f798eebe5f",
        pattern: ">{minimum} ? (minimum => version",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Requirements.pm",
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
            "regex parse error:\n    >{minimum} ? (minimum => version\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 4516usize,
        id: "c24153e91f533ab3",
        pattern: ">{maximum} ? (maximum => version",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/Requirements.pm",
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
            "regex parse error:\n    >{maximum} ? (maximum => version\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 4518usize,
        id: "b6fc44f1d509aadf",
        pattern: "?:(?:bayes|time)=\\S",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/post-ga-analysis.pl",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 0: quantifier with nothing to repeat"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ?:(?:bayes|time)=\\S\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 4519usize,
        id: "78f8550827b57e9b",
        pattern: "?:[A-Za-z0-9_,]+\\s",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/contrib/samailoffset",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 0: quantifier with nothing to repeat"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ?:[A-Za-z0-9_,]+\\s\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 5393usize,
        id: "15c2cb6ef1c01d7e",
        pattern: "[(){}[\\]<>.,;:'\"!?+\\-=*\\/\\\\|&%^$#@~`]",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Ansi/AnsiUtils.php",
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
            "regex parse error:\n    [(){}[\\]<>.,;:'\"!?+\\-=*\\/\\\\|&%^$#@~`]\n    ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 5399usize,
        id: "83d0f782ac28ca5a",
        pattern: "[*()\\r\\n\\0\\\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/password/password.php",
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
            "regex parse error:\n    [*()\\r\\n\\0\\\\]\n            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 5620usize,
        id: "f498fd61960659a5",
        pattern: "[\\(\\)\\<\\>\\\\.\\[\\]@,;:\"]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/bootstrap.php",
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
            "regex parse error:\n    [\\(\\)\\<\\>\\\\.\\[\\]@,;:\"]\n         ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 5621usize,
        id: "f4410c7ee059cfb6",
        pattern: "[\\(\\)\\[\\]\\{\\}\\/\\\\\\,\\;\\:\\=\\*\\'\\`\\<\\>\\^]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/nexus.pm",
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
            "regex parse error:\n    [\\(\\)\\[\\]\\{\\}\\/\\\\\\,\\;\\:\\=\\*\\'\\`\\<\\>\\^]\n                                   ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 5629usize,
        id: "d7d903fb7876b99d",
        pattern: "[\\000-\\010\\013\\014\\016-\\037\\177-\\377]",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
            "regex parse error:\n    [\\000-\\010\\013\\014\\016-\\037\\177-\\377]\n     ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 5673usize,
        id: "6aeb24807fd3fdf2",
        pattern: "[\\b<](.+@.+)[\\b>]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/archive/archive.php",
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
            "regex parse error:\n    [\\b<](.+@.+)[\\b>]\n     ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 5693usize,
        id: "b72ebcebd64a18fe",
        pattern: "[\\p{Alnum}\\u{00A9}-\\u{1f9ff}_][\\p{Alnum}\\p{Pd}\\u{00A9}-\\u{1f9ff}_()\\. ]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/regex.rb",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 12: malformed hex escape"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    [\\p{Alnum}\\u{00A9}-\\u{1f9ff}_][\\p{Alnum}\\p{Pd}\\u{00A9}-\\u{1f9ff}_()\\. ]*\n     ^^^^^^^^^\nerror: Unicode property not found",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 5741usize,
        id: "46198c9870386798",
        pattern: "[\\s\\t\\n\\r\\0\\x0B]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_vcard.php",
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
            "regex parse error:\n    [\\s\\t\\n\\r\\0\\x0B]\n             ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 5756usize,
        id: "a6c3b0ea9ca25740",
        pattern: "[\\t\\n\\r\\0\\x0B:\\/]+\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/vcard_attachments/vcard_attachments.php",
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
            "regex parse error:\n    [\\t\\n\\r\\0\\x0B:\\/]+\\s*\n           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 5757usize,
        id: "e7e0ea8ad98246f9",
        pattern: "[\\t\\n\\r\\0\\x0B]+\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/zipdownload/zipdownload.php",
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
            "regex parse error:\n    [\\t\\n\\r\\0\\x0B]+\\s*\n           ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 5763usize,
        id: "7701fb2c09f4fc18",
        pattern: "[\\t\\r\\0\\x0B]+\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message.php",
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
            "regex parse error:\n    [\\t\\r\\0\\x0B]+\\n\n         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 5925usize,
        id: "1c9255270ef29fe7",
        pattern: "[^? \\000-\\037\\177-\\377]+",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
            "regex parse error:\n    [^? \\000-\\037\\177-\\377]+\n        ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 5967usize,
        id: "4cd6b568edaf9fff",
        pattern: "[^\\040\\041\\043-\\133\\135-\\176]",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
            "regex parse error:\n    [^\\040\\041\\043-\\133\\135-\\176]\n      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 5977usize,
        id: "ccddb6335aeb9466",
        pattern: "[^\\\\]\\${?([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/Squiz/Sniffs/NamingConventions/ValidVariableNameSniff.php",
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
            "regex parse error:\n    [^\\\\]\\${?([a-zA-Z_\\x7f-\\xff][a-zA-Z0-9_\\x7f-\\xff]*)\n            ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 6203usize,
        id: "f6b24f0510b6532f",
        pattern: "[a-z]{,10}_x64.sys\\x00hMZ\\x00",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_waterbug.yar",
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
            "regex parse error:\n    [a-z]{,10}_x64.sys\\x00hMZ\\x00\n          ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 6235usize,
        id: "f38590d63c422801",
        pattern: "\\#(?:\\h{3}|\\h{4}|\\h{6}|\\h{8})",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/banzai/color_parser.rb",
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
            "regex parse error:\n    \\#(?:\\h{3}|\\h{4}|\\h{6}|\\h{8})\n         ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 6239usize,
        id: "424199c14d0459a7",
        pattern: "\\#\\# \\s* no \\s+ critic \\s* (?:qw)? [([\"'] ([\\s\\w:,]+) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Annotation.pm",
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
            "regex parse error:\n    \\#\\# \\s* no \\s+ critic \\s* (?:qw)? [([\"'] ([\\s\\w:,]+) \n                                       ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 6266usize,
        id: "f45e53dbcaeb1c52",
        pattern: "\\$({?)([a-zA-Z_][a-zA-Z0-9_]*)(}?)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/os/linux/elf/os.rb",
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
            "regex parse error:\n    \\$({?)([a-zA-Z_][a-zA-Z0-9_]*)(}?)\n       ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 6348usize,
        id: "2bb512f15caf9b66",
        pattern: "\\${(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?j}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?n}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?d}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?i}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?:}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?l}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?d}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?a}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?p}?",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/Log4Shell/log4shell.rules",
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
            "regex parse error:\n    \\${(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?j}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?n}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?d}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?i}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?:}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?l}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?d}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?a}?(?:\\${upper:|\\${lower:|\\${env:[^:]+:-|\\${::-)?p}?\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 6350usize,
        id: "e4c4540524b874c2",
        pattern: "\\${(?<name>[a-zA-Z_.][a-zA-Z0-9_.]*)(:(?<default>[^}]*))?}",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/logstash-core/lib/logstash/util/substitution_variables.rb",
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
            "regex parse error:\n    \\${(?<name>[a-zA-Z_.][a-zA-Z0-9_.]*)(:(?<default>[^}]*))?}\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 6517usize,
        id: "dfd38e6e13fabaad",
        pattern: "\\(Version\\s*(\\S",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Glimmer.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 15: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\(Version\\s*(\\S\n                ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 6560usize,
        id: "303d783ebfc757e7",
        pattern: "\\*[\\w\\.\\-\\_\\:\\+\\=\\>\\<\\!\\?\\d]+\\*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/BetterThanTomorrow/calva/blob/4c99d3ef0415ed87eba8c657d9da1db153a461f8/clojure.tmLanguage.json",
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
            "regex parse error:\n    \\*[\\w\\.\\-\\_\\:\\+\\=\\>\\<\\!\\?\\d]+\\*\n                     ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 6589usize,
        id: "72aa1a477de5e571",
        pattern: "\\-\\s+)[^\\'\\\"]\\S",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 5: unexpected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    \\-\\s+)[^\\'\\\"]\\S\n         ^\nerror: unopened group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 6702usize,
        id: "af11b11a8219626b",
        pattern: "\\.\\.|/\\.|[[\\\\:?*~]|\\@\\{",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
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
            "regex parse error:\n    \\.\\.|/\\.|[[\\\\:?*~]|\\@\\{\n             ^\nerror: unclosed character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_ec78e34b5130aa7f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC78E34B5130AA7F,
        GROUP_NAME,
        "count_pcre_frame_s_src_s_ec78e34b5130aa7f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec78e34b5130aa7f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec78e34b5130aa7f)]
    fn native_ec78e34b5130aa7f(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec78e34b5130aa7f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15c2cb6ef1c01d7e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15C2CB6EF1C01D7E,
        GROUP_NAME,
        "count_pcre_pattern_15c2cb6ef1c01d7e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::space_run(args = (8usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::alternating(args = (10usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15c2cb6ef1c01d7e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15c2cb6ef1c01d7e)]
    fn native_15c2cb6ef1c01d7e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15c2cb6ef1c01d7e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_83d0f782ac28ca5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_83D0F782AC28CA5A,
        GROUP_NAME,
        "count_pcre_r_n_0_83d0f782ac28ca5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_83d0f782ac28ca5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_83d0f782ac28ca5a)]
    fn native_83d0f782ac28ca5a(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_83d0f782ac28ca5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f498fd61960659a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F498FD61960659A5,
        GROUP_NAME,
        "count_pcre_pattern_f498fd61960659a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f498fd61960659a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f498fd61960659a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f498fd61960659a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f498fd61960659a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f498fd61960659a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f498fd61960659a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f498fd61960659a5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f498fd61960659a5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f498fd61960659a5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f498fd61960659a5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f498fd61960659a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f498fd61960659a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f498fd61960659a5)]
    fn native_f498fd61960659a5(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f498fd61960659a5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4410c7ee059cfb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4410C7EE059CFB6,
        GROUP_NAME,
        "count_pcre_pattern_f4410c7ee059cfb6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4410c7ee059cfb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4410c7ee059cfb6)]
    fn native_f4410c7ee059cfb6(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4410c7ee059cfb6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d7d903fb7876b99d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D7D903FB7876B99D,
        GROUP_NAME,
        "count_pcre_000_010_013_014_d7d903fb7876b99d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::space_run(args = (8usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::alternating(args = (10usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d7d903fb7876b99d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d7d903fb7876b99d)]
    fn native_d7d903fb7876b99d(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d7d903fb7876b99d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6aeb24807fd3fdf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6AEB24807FD3FDF2, GROUP_NAME, "count_pcre_b_b_6aeb24807fd3fdf2")]
    #[bench::empty(args = (0usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6aeb24807fd3fdf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6aeb24807fd3fdf2)]
    fn native_6aeb24807fd3fdf2(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6aeb24807fd3fdf2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46198c9870386798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46198C9870386798,
        GROUP_NAME,
        "count_pcre_s_t_n_r_46198c9870386798"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46198c9870386798)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46198c9870386798)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46198c9870386798)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46198c9870386798)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46198c9870386798)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46198c9870386798)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46198c9870386798)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46198c9870386798)]
    #[bench::space_run(args = (8usize), setup = setup_native_46198c9870386798)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46198c9870386798)]
    #[bench::alternating(args = (10usize), setup = setup_native_46198c9870386798)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46198c9870386798)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46198c9870386798)]
    fn native_46198c9870386798(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46198c9870386798"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a6c3b0ea9ca25740(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A6C3B0EA9CA25740,
        GROUP_NAME,
        "count_pcre_t_n_r_0_a6c3b0ea9ca25740"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::space_run(args = (8usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::alternating(args = (10usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a6c3b0ea9ca25740)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a6c3b0ea9ca25740)]
    fn native_a6c3b0ea9ca25740(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a6c3b0ea9ca25740"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e7e0ea8ad98246f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E7E0EA8AD98246F9,
        GROUP_NAME,
        "count_pcre_t_n_r_0_e7e0ea8ad98246f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::space_run(args = (8usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::alternating(args = (10usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e7e0ea8ad98246f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e7e0ea8ad98246f9)]
    fn native_e7e0ea8ad98246f9(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e7e0ea8ad98246f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7701fb2c09f4fc18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7701FB2C09F4FC18,
        GROUP_NAME,
        "count_pcre_t_r_0_x0b_7701fb2c09f4fc18"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::space_run(args = (8usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::alternating(args = (10usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7701fb2c09f4fc18)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7701fb2c09f4fc18)]
    fn native_7701fb2c09f4fc18(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7701fb2c09f4fc18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c9255270ef29fe7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C9255270EF29FE7,
        GROUP_NAME,
        "count_pcre_000_037_177_377_1c9255270ef29fe7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c9255270ef29fe7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c9255270ef29fe7)]
    fn native_1c9255270ef29fe7(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c9255270ef29fe7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4cd6b568edaf9fff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4CD6B568EDAF9FFF,
        GROUP_NAME,
        "count_pcre_040_041_043_133_4cd6b568edaf9fff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::space_run(args = (8usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::alternating(args = (10usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4cd6b568edaf9fff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4cd6b568edaf9fff)]
    fn native_4cd6b568edaf9fff(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4cd6b568edaf9fff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccddb6335aeb9466(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCDDB6335AEB9466,
        GROUP_NAME,
        "count_pcre_a_za_z_x7f_ccddb6335aeb9466"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccddb6335aeb9466)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccddb6335aeb9466)]
    fn native_ccddb6335aeb9466(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccddb6335aeb9466"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f6b24f0510b6532f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F6B24F0510B6532F,
        GROUP_NAME,
        "count_pcre_a_z_10_x64_f6b24f0510b6532f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::space_run(args = (8usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::alternating(args = (10usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f6b24f0510b6532f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f6b24f0510b6532f)]
    fn native_f6b24f0510b6532f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f6b24f0510b6532f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f38590d63c422801(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F38590D63C422801,
        GROUP_NAME,
        "count_pcre_h_3_h_4_f38590d63c422801"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f38590d63c422801)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f38590d63c422801)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f38590d63c422801)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f38590d63c422801)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f38590d63c422801)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f38590d63c422801)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f38590d63c422801)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f38590d63c422801)]
    #[bench::space_run(args = (8usize), setup = setup_native_f38590d63c422801)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f38590d63c422801)]
    #[bench::alternating(args = (10usize), setup = setup_native_f38590d63c422801)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f38590d63c422801)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f38590d63c422801)]
    fn native_f38590d63c422801(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f38590d63c422801"
        );
        std::hint::black_box(result)
    }
    fn setup_native_424199c14d0459a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_424199C14D0459A7,
        GROUP_NAME,
        "count_pcre_s_no_s_critic_424199c14d0459a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_424199c14d0459a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_424199c14d0459a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_424199c14d0459a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_424199c14d0459a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_424199c14d0459a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_424199c14d0459a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_424199c14d0459a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_424199c14d0459a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_424199c14d0459a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_424199c14d0459a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_424199c14d0459a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_424199c14d0459a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_424199c14d0459a7)]
    fn native_424199c14d0459a7(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_424199c14d0459a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f45e53dbcaeb1c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F45E53DBCAEB1C52,
        GROUP_NAME,
        "count_pcre_a_za_z_a_f45e53dbcaeb1c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::space_run(args = (8usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::alternating(args = (10usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f45e53dbcaeb1c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f45e53dbcaeb1c52)]
    fn native_f45e53dbcaeb1c52(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f45e53dbcaeb1c52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2bb512f15caf9b66(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2BB512F15CAF9B66,
        GROUP_NAME,
        "count_pcre_upper_lower_env_j_2bb512f15caf9b66"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::space_run(args = (8usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::alternating(args = (10usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2bb512f15caf9b66)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2bb512f15caf9b66)]
    fn native_2bb512f15caf9b66(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2bb512f15caf9b66"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4c4540524b874c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4C4540524B874C2,
        GROUP_NAME,
        "count_pcre_name_a_za_z_e4c4540524b874c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4c4540524b874c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4c4540524b874c2)]
    fn native_e4c4540524b874c2(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4c4540524b874c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_303d783ebfc757e7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_303D783EBFC757E7, GROUP_NAME, "count_pcre_w_d_303d783ebfc757e7")]
    #[bench::empty(args = (0usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::space_run(args = (8usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::alternating(args = (10usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_303d783ebfc757e7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_303d783ebfc757e7)]
    fn native_303d783ebfc757e7(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_303d783ebfc757e7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_af11b11a8219626b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AF11B11A8219626B,
        GROUP_NAME,
        "count_pcre_pattern_af11b11a8219626b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_af11b11a8219626b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_af11b11a8219626b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_af11b11a8219626b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_af11b11a8219626b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_af11b11a8219626b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_af11b11a8219626b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_af11b11a8219626b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_af11b11a8219626b)]
    #[bench::space_run(args = (8usize), setup = setup_native_af11b11a8219626b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_af11b11a8219626b)]
    #[bench::alternating(args = (10usize), setup = setup_native_af11b11a8219626b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_af11b11a8219626b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_af11b11a8219626b)]
    fn native_af11b11a8219626b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_af11b11a8219626b"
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
                criterion::BenchmarkId::new(NATIVE_EC78E34B5130AA7F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec78e34b5130aa7f(regime);
                    bencher.iter(|| native_ec78e34b5130aa7f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15C2CB6EF1C01D7E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15c2cb6ef1c01d7e(regime);
                    bencher.iter(|| native_15c2cb6ef1c01d7e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_83D0F782AC28CA5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_83d0f782ac28ca5a(regime);
                    bencher.iter(|| native_83d0f782ac28ca5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F498FD61960659A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f498fd61960659a5(regime);
                    bencher.iter(|| native_f498fd61960659a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4410C7EE059CFB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4410c7ee059cfb6(regime);
                    bencher.iter(|| native_f4410c7ee059cfb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D7D903FB7876B99D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d7d903fb7876b99d(regime);
                    bencher.iter(|| native_d7d903fb7876b99d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6AEB24807FD3FDF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6aeb24807fd3fdf2(regime);
                    bencher.iter(|| native_6aeb24807fd3fdf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46198C9870386798.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46198c9870386798(regime);
                    bencher.iter(|| native_46198c9870386798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A6C3B0EA9CA25740.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a6c3b0ea9ca25740(regime);
                    bencher.iter(|| native_a6c3b0ea9ca25740(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E7E0EA8AD98246F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e7e0ea8ad98246f9(regime);
                    bencher.iter(|| native_e7e0ea8ad98246f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7701FB2C09F4FC18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7701fb2c09f4fc18(regime);
                    bencher.iter(|| native_7701fb2c09f4fc18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C9255270EF29FE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c9255270ef29fe7(regime);
                    bencher.iter(|| native_1c9255270ef29fe7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4CD6B568EDAF9FFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4cd6b568edaf9fff(regime);
                    bencher.iter(|| native_4cd6b568edaf9fff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCDDB6335AEB9466.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccddb6335aeb9466(regime);
                    bencher.iter(|| native_ccddb6335aeb9466(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F6B24F0510B6532F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f6b24f0510b6532f(regime);
                    bencher.iter(|| native_f6b24f0510b6532f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F38590D63C422801.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f38590d63c422801(regime);
                    bencher.iter(|| native_f38590d63c422801(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_424199C14D0459A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_424199c14d0459a7(regime);
                    bencher.iter(|| native_424199c14d0459a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F45E53DBCAEB1C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f45e53dbcaeb1c52(regime);
                    bencher.iter(|| native_f45e53dbcaeb1c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2BB512F15CAF9B66.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2bb512f15caf9b66(regime);
                    bencher.iter(|| native_2bb512f15caf9b66(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4C4540524B874C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4c4540524b874c2(regime);
                    bencher.iter(|| native_e4c4540524b874c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_303D783EBFC757E7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_303d783ebfc757e7(regime);
                    bencher.iter(|| native_303d783ebfc757e7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AF11B11A8219626B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_af11b11a8219626b(regime);
                    bencher.iter(|| native_af11b11a8219626b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_EC78E34B5130AA7F , NATIVE_15C2CB6EF1C01D7E , NATIVE_83D0F782AC28CA5A , NATIVE_F498FD61960659A5 , NATIVE_F4410C7EE059CFB6 , NATIVE_D7D903FB7876B99D , NATIVE_6AEB24807FD3FDF2 , NATIVE_46198C9870386798 , NATIVE_A6C3B0EA9CA25740 , NATIVE_E7E0EA8AD98246F9 , NATIVE_7701FB2C09F4FC18 , NATIVE_1C9255270EF29FE7 , NATIVE_4CD6B568EDAF9FFF , NATIVE_CCDDB6335AEB9466 , NATIVE_F6B24F0510B6532F , NATIVE_F38590D63C422801 , NATIVE_424199C14D0459A7 , NATIVE_F45E53DBCAEB1C52 , NATIVE_2BB512F15CAF9B66 , NATIVE_E4C4540524B874C2 , NATIVE_303D783EBFC757E7 , NATIVE_AF11B11A8219626B] , } , } ,);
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
