//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_foreign_syntax_001";
regexity::regex!(
    Native1,
    "(?:https?://)?(?:www\\.)?instagram\\.com/(?:(?:(?:(?<type>p|reel|tv)/)(?<post_id>[\\w-]{11}))|(?<handle>[\\w.]{,30}))/?(?:\\?.*)?",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, "(?:{{|{%|{#)(.*)(?:}}|%}|#})", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(
    Native5,
    "(?|var:preset\\|duotone\\|(\\S+)|var\\(--wp--preset--duotone--(\\S+)\\))",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native7, "([\\000-\\037])", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "([\\x22\\x5c\\n\\r\\t\\f\\b])", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native11,
    "([A-Za-z0-9]{2,10}_){,2}Win32\\.dll\\x00",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native14,
    "(\\.(tar|cpio|pax)\\.(gz|bz2|lz|xz|zst|Z))\\Z",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native17,
    "(\\d+(?:\\.\\d+)*)\\s*(\\([^)]+\\))?\\Z",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native20, "(^|;|{|})O:[0-9]+:\"", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(^|\\n)\\h+\\*\\h?", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "(__(\\h{40})__)", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Native23, "(`{[{%].+[}%]}`)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native26, "({(-?)([a-z]\\w*)})", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native30,
    "/(?:[rvV]_?)?(\\d+\\.\\d+(?:\\.\\d+){,2})",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 921usize,
        id: "056c6ec1ae077f76",
        pattern: "(?:Specification:\\s*)?([^\\n]",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_specifications.pl",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 28: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?:Specification:\\s*)?([^\\n]\n                          ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 1099usize,
        id: "0c2c41a7f5f34a4f",
        pattern: "(?:https?://)?(?:www\\.)?instagram\\.com/(?:(?:(?:(?<type>p|reel|tv)/)(?<post_id>[\\w-]{11}))|(?<handle>[\\w.]{,30}))/?(?:\\?.*)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/instagram_tag.rb",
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
            "regex parse error:\n    (?:https?://)?(?:www\\.)?instagram\\.com/(?:(?:(?:(?<type>p|reel|tv)/)(?<post_id>[\\w-]{11}))|(?<handle>[\\w.]{,30}))/?(?:\\?.*)?\n                                                                                                               ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 1116usize,
        id: "0210021d8bda4926",
        pattern: "(?:{{|{%|{#)(.*)(?:}}|%}|#})",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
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
            "regex parse error:\n    (?:{{|{%|{#)(.*)(?:}}|%}|#})\n       ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 1376usize,
        id: "381ad05d26a5d302",
        pattern: "(?<version>\\d",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/dev/timings.pl",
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
            "regex parse error:\n    (?<version>\\d\n    ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 1456usize,
        id: "2f6d9959c16d0efc",
        pattern: "(?i)(\\$|@|\\%+)\\d?[a-z0-9_\\x{7f}-\\x{7fffffff}][a-z0-9_\\x{7f}-\\x{7fffffff}]*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 44: invalid code point in escape"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?i)(\\$|@|\\%+)\\d?[a-z0-9_\\x{7f}-\\x{7fffffff}][a-z0-9_\\x{7f}-\\x{7fffffff}]*\n                                       ^^^^^^^^\nerror: hexadecimal literal is not a Unicode scalar value",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 1782usize,
        id: "68ad37c8cda29747",
        pattern: "(?|var:preset\\|duotone\\|(\\S+)|var\\(--wp--preset--duotone--(\\S+)\\))",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-duotone.php",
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
            "regex parse error:\n    (?|var:preset\\|duotone\\|(\\S+)|var\\(--wp--preset--duotone--(\\S+)\\))\n      ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 2390usize,
        id: "a8935ab59a9059fc",
        pattern: "([\\\"\\'](.+?)[\\\"\\']|(\\S+))\\s+(.",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/nexus.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 30: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([\\\"\\'](.+?)[\\\"\\']|(\\S+))\\s+(.\n                                ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 2401usize,
        id: "13d40e68191b29bb",
        pattern: "([\\000-\\037])",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/lib/dumpvar.pl",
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
            "regex parse error:\n    ([\\000-\\037])\n      ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 2454usize,
        id: "7a087d23359455a6",
        pattern: "([\\x22\\x5c\\n\\r\\t\\f\\b])",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/JSON/PP.pm",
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
            "regex parse error:\n    ([\\x22\\x5c\\n\\r\\t\\f\\b])\n                      ^^\nerror: invalid escape sequence found in character class",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2511usize,
        id: "07c7215e63afbe19",
        pattern: "([^\\W\\d]\\w*(?:::\\w",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Metadata.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 18: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ([^\\W\\d]\\w*(?:::\\w\n               ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 2548usize,
        id: "a470b0d61d90dce9",
        pattern: "([a-zA-Z0-9]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsserver.perl",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 12: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some("regex parse error:\n    ([a-zA-Z0-9]\n    ^\nerror: unclosed group"),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 2374usize,
        id: "02de969cc51c4439",
        pattern: "([A-Za-z0-9]{2,10}_){,2}Win32\\.dll\\x00",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/APT_Turla_RUAG.yar",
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
            "regex parse error:\n    ([A-Za-z0-9]{2,10}_){,2}Win32\\.dll\\x00\n                         ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 2377usize,
        id: "4f610a681be5313a",
        pattern: "([A-Za-z\\.\\-\\*]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/selex.pm",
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
            "regex parse error:\n    ([A-Za-z\\.\\-\\*]\n    ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 2367usize,
        id: "a4fdca8d4cfacbe2",
        pattern: "([A-Z][-A-Za-z]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
            "regex parse error:\n    ([A-Z][-A-Za-z]\n    ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 2612usize,
        id: "a5c4c5b37035fab3",
        pattern: "(\\.(tar|cpio|pax)\\.(gz|bz2|lz|xz|zst|Z))\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/extend/pathname.rb",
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
            "regex parse error:\n    (\\.(tar|cpio|pax)\\.(gz|bz2|lz|xz|zst|Z))\\Z\n                                            ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 2653usize,
        id: "54774312dacdeab6",
        pattern: "(\\S*)\\]\\s*(\\w",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Profile.pm",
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
            "regex parse error:\n    (\\S*)\\]\\s*(\\w\n              ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 2668usize,
        id: "1b67eaa7bbe7e4c2",
        pattern: "(\\S+)\\s+-\\s+(\\S.",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installhtml",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 16: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (\\S+)\\s+-\\s+(\\S.\n                ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 2718usize,
        id: "93bb0e24d8bfebda",
        pattern: "(\\d+(?:\\.\\d+)*)\\s*(\\([^)]+\\))?\\Z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/sparkle.rb",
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
            "regex parse error:\n    (\\d+(?:\\.\\d+)*)\\s*(\\([^)]+\\))?\\Z\n                                  ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 2754usize,
        id: "da7b837afaae0c77",
        pattern: "(\\d+)\\s+(\\d+)/) || (/^\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Genemark.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 14: unexpected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (\\d+)\\s+(\\d+)/) || (/^\\s\n                  ^\nerror: unopened group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 2857usize,
        id: "19b2d60dfa3e1160",
        pattern: "(\\w+)=\\s?(\\S[^\\n]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/AlignIO/arp.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 17: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (\\w+)=\\s?(\\S[^\\n]\n             ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 2940usize,
        id: "cfa8daa3476cefbf",
        pattern: "(^|;|{|})O:[0-9]+:\"",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
            "regex parse error:\n    (^|;|{|})O:[0-9]+:\"\n         ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 2969usize,
        id: "a8c410b21494b816",
        pattern: "(^|\\n)\\h+\\*\\h?",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/build/controllers/PhpDocController.php",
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
            "regex parse error:\n    (^|\\n)\\h+\\*\\h?\n          ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 2979usize,
        id: "8a72e5b7ba0d0a4f",
        pattern: "(__(\\h{40})__)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
            "regex parse error:\n    (__(\\h{40})__)\n        ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 2990usize,
        id: "485b30cb0c02ae8d",
        pattern: "(`{[{%].+[}%]}`)",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/Rakefile",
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
            "regex parse error:\n    (`{[{%].+[}%]}`)\n       ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1811usize,
        id: "de60d612ffc5ecec",
        pattern: "(ATGC\\sratios:\\s",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SearchIO/erpin.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 16: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (ATGC\\sratios:\\s\n    ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 3058usize,
        id: "a2a7a9b749ff27bb",
        pattern: "(fix|feat):(.",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_compliance.pl",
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
            "regex parse error:\n    (fix|feat):(.\n               ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 3251usize,
        id: "226a2c2868a12b3f",
        pattern: "({(-?)([a-z]\\w*)})",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube.php",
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
            "regex parse error:\n    ({(-?)([a-z]\\w*)})\n     ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 3260usize,
        id: "20ad04070f1a9481",
        pattern: ")[^\\'\\\"]\\S*\\s*:(?:\\s",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 0: unexpected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    )[^\\'\\\"]\\S*\\s*:(?:\\s\n    ^\nerror: unopened group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 3261usize,
        id: "b38b3b3cc7703cca",
        pattern: "*)\\s+([-0-9.",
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
            "regex parse error:\n    *)\\s+([-0-9.\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 3262usize,
        id: "b9776a6ddf128265",
        pattern: "+?\\s+(?:'[^'",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/TreeIO/nexus.pm",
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
            "regex parse error:\n    +?\\s+(?:'[^'\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 3567usize,
        id: "a7c52a9a7c2e1255",
        pattern: "/(?:[rvV]_?)?(\\d+\\.\\d+(?:\\.\\d+){,2})",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version.rb",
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
            "regex parse error:\n    /(?:[rvV]_?)?(\\d+\\.\\d+(?:\\.\\d+){,2})\n                                    ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 3711usize,
        id: "04557bcf30c86dce",
        pattern: ":(?:\\s+(?:\\#.",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
            "regex parse error:\n    :(?:\\s+(?:\\#.\n           ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_0c2c41a7f5f34a4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C2C41A7F5F34A4F,
        GROUP_NAME,
        "count_pcre_https_www_instagram_com_0c2c41a7f5f34a4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c2c41a7f5f34a4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c2c41a7f5f34a4f)]
    fn native_0c2c41a7f5f34a4f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c2c41a7f5f34a4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0210021d8bda4926(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0210021D8BDA4926,
        GROUP_NAME,
        "count_pcre_pattern_0210021d8bda4926"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0210021d8bda4926)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0210021d8bda4926)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0210021d8bda4926)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0210021d8bda4926)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0210021d8bda4926)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0210021d8bda4926)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0210021d8bda4926)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0210021d8bda4926)]
    #[bench::space_run(args = (8usize), setup = setup_native_0210021d8bda4926)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0210021d8bda4926)]
    #[bench::alternating(args = (10usize), setup = setup_native_0210021d8bda4926)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0210021d8bda4926)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0210021d8bda4926)]
    fn native_0210021d8bda4926(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0210021d8bda4926"
        );
        std::hint::black_box(result)
    }
    fn setup_native_68ad37c8cda29747(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_68AD37C8CDA29747,
        GROUP_NAME,
        "count_pcre_var_preset_duotone_s_68ad37c8cda29747"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::zero_run(args = (7usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::space_run(args = (8usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::newline_run(args = (9usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::alternating(args = (10usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_68ad37c8cda29747)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_68ad37c8cda29747)]
    fn native_68ad37c8cda29747(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_68ad37c8cda29747"
        );
        std::hint::black_box(result)
    }
    fn setup_native_13d40e68191b29bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_13D40E68191B29BB,
        GROUP_NAME,
        "count_pcre_000_037_13d40e68191b29bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::space_run(args = (8usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::alternating(args = (10usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_13d40e68191b29bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_13d40e68191b29bb)]
    fn native_13d40e68191b29bb(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_13d40e68191b29bb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a087d23359455a6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A087D23359455A6,
        GROUP_NAME,
        "count_pcre_x22_x5c_n_r_7a087d23359455a6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a087d23359455a6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a087d23359455a6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a087d23359455a6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a087d23359455a6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a087d23359455a6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a087d23359455a6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a087d23359455a6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a087d23359455a6)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a087d23359455a6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a087d23359455a6)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a087d23359455a6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a087d23359455a6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a087d23359455a6)]
    fn native_7a087d23359455a6(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a087d23359455a6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02de969cc51c4439(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02DE969CC51C4439,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_02de969cc51c4439"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02de969cc51c4439)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02de969cc51c4439)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02de969cc51c4439)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02de969cc51c4439)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02de969cc51c4439)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02de969cc51c4439)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02de969cc51c4439)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02de969cc51c4439)]
    #[bench::space_run(args = (8usize), setup = setup_native_02de969cc51c4439)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02de969cc51c4439)]
    #[bench::alternating(args = (10usize), setup = setup_native_02de969cc51c4439)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02de969cc51c4439)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02de969cc51c4439)]
    fn native_02de969cc51c4439(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02de969cc51c4439"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a5c4c5b37035fab3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A5C4C5B37035FAB3,
        GROUP_NAME,
        "count_pcre_tar_cpio_pax_gz_a5c4c5b37035fab3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::space_run(args = (8usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::alternating(args = (10usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a5c4c5b37035fab3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a5c4c5b37035fab3)]
    fn native_a5c4c5b37035fab3(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a5c4c5b37035fab3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_93bb0e24d8bfebda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_93BB0E24D8BFEBDA,
        GROUP_NAME,
        "count_pcre_d_d_s_z_93bb0e24d8bfebda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::space_run(args = (8usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::alternating(args = (10usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_93bb0e24d8bfebda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_93bb0e24d8bfebda)]
    fn native_93bb0e24d8bfebda(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_93bb0e24d8bfebda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cfa8daa3476cefbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CFA8DAA3476CEFBF,
        GROUP_NAME,
        "count_pcre_o_0_9_cfa8daa3476cefbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::space_run(args = (8usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::alternating(args = (10usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cfa8daa3476cefbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cfa8daa3476cefbf)]
    fn native_cfa8daa3476cefbf(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cfa8daa3476cefbf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8c410b21494b816(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8C410B21494B816,
        GROUP_NAME,
        "count_pcre_n_h_h_a8c410b21494b816"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8c410b21494b816)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8c410b21494b816)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8c410b21494b816)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8c410b21494b816)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8c410b21494b816)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8c410b21494b816)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8c410b21494b816)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8c410b21494b816)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8c410b21494b816)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8c410b21494b816)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8c410b21494b816)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8c410b21494b816)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8c410b21494b816)]
    fn native_a8c410b21494b816(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8c410b21494b816"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a72e5b7ba0d0a4f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8A72E5B7BA0D0A4F,
        GROUP_NAME,
        "count_pcre_h_40_8a72e5b7ba0d0a4f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a72e5b7ba0d0a4f)]
    fn native_8a72e5b7ba0d0a4f(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a72e5b7ba0d0a4f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_485b30cb0c02ae8d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_485B30CB0C02AE8D,
        GROUP_NAME,
        "count_pcre_pattern_485b30cb0c02ae8d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::space_run(args = (8usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::alternating(args = (10usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_485b30cb0c02ae8d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_485b30cb0c02ae8d)]
    fn native_485b30cb0c02ae8d(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_485b30cb0c02ae8d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_226a2c2868a12b3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_226A2C2868A12B3F,
        GROUP_NAME,
        "count_pcre_a_z_w_226a2c2868a12b3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::space_run(args = (8usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::alternating(args = (10usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_226a2c2868a12b3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_226a2c2868a12b3f)]
    fn native_226a2c2868a12b3f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_226a2c2868a12b3f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a7c52a9a7c2e1255(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A7C52A9A7C2E1255,
        GROUP_NAME,
        "count_pcre_rvv_d_d_d_a7c52a9a7c2e1255"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::space_run(args = (8usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::alternating(args = (10usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a7c52a9a7c2e1255)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a7c52a9a7c2e1255)]
    fn native_a7c52a9a7c2e1255(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a7c52a9a7c2e1255"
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
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C2C41A7F5F34A4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c2c41a7f5f34a4f(regime);
                    bencher.iter(|| native_0c2c41a7f5f34a4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0210021D8BDA4926.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0210021d8bda4926(regime);
                    bencher.iter(|| native_0210021d8bda4926(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_68AD37C8CDA29747.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_68ad37c8cda29747(regime);
                    bencher.iter(|| native_68ad37c8cda29747(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_13D40E68191B29BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_13d40e68191b29bb(regime);
                    bencher.iter(|| native_13d40e68191b29bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A087D23359455A6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a087d23359455a6(regime);
                    bencher.iter(|| native_7a087d23359455a6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02DE969CC51C4439.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02de969cc51c4439(regime);
                    bencher.iter(|| native_02de969cc51c4439(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A5C4C5B37035FAB3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a5c4c5b37035fab3(regime);
                    bencher.iter(|| native_a5c4c5b37035fab3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_93BB0E24D8BFEBDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_93bb0e24d8bfebda(regime);
                    bencher.iter(|| native_93bb0e24d8bfebda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CFA8DAA3476CEFBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cfa8daa3476cefbf(regime);
                    bencher.iter(|| native_cfa8daa3476cefbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8C410B21494B816.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8c410b21494b816(regime);
                    bencher.iter(|| native_a8c410b21494b816(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A72E5B7BA0D0A4F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a72e5b7ba0d0a4f(regime);
                    bencher.iter(|| native_8a72e5b7ba0d0a4f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_485B30CB0C02AE8D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_485b30cb0c02ae8d(regime);
                    bencher.iter(|| native_485b30cb0c02ae8d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_226A2C2868A12B3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_226a2c2868a12b3f(regime);
                    bencher.iter(|| native_226a2c2868a12b3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A7C52A9A7C2E1255.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a7c52a9a7c2e1255(regime);
                    bencher.iter(|| native_a7c52a9a7c2e1255(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_0C2C41A7F5F34A4F , NATIVE_0210021D8BDA4926 , NATIVE_68AD37C8CDA29747 , NATIVE_13D40E68191B29BB , NATIVE_7A087D23359455A6 , NATIVE_02DE969CC51C4439 , NATIVE_A5C4C5B37035FAB3 , NATIVE_93BB0E24D8BFEBDA , NATIVE_CFA8DAA3476CEFBF , NATIVE_A8C410B21494B816 , NATIVE_8A72E5B7BA0D0A4F , NATIVE_485B30CB0C02AE8D , NATIVE_226A2C2868A12B3F , NATIVE_A7C52A9A7C2E1255] , } , } ,);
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
