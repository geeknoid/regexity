//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_foreign_syntax_005";
regexity::regex!(
    Native0,
    "^\\h+\\s+refs/tags/(.+?)(?:\\^{})?$",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "^\\{\\{\\$NEXT\\}\\}\\h*\\R+\\h+\\S",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native3, "^ETag: \"(\\h+)\"", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "^a:([0-9]+):{(.*)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, "^a:[0-9]+:{.*;}$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "^{}(?:\\s+\\#.*)?\\z", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, "if ?\\(\\$_POST\\[Submit\\]\\) ?{", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native11,
    "https://(?:clips|player|www)\\.twitch\\.tv/(?:(?:embed\\?clip=|\\w+/clip/)|(?:\\?video=|videos/))(?<id>[a-zA-Z0-9-]{,100})(?:&[^$]+)?",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "https://speakerdeck\\.com/player/(?<id>\\w{,32})",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "L<(?:[^|>]+\\|)?\\K/", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "https?://(?:open\\.spotify\\.com/)(?<type>track|artist|playlist|album|episode|show)/(?<id>\\w{,22})(?:\\?si=[\\w-]+)?",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "https?://(?:www|app\\.)?(?:codesandbox\\.io/embed/)(?<id>[\\w-]{,60})(?:\\?)?(?<options>\\S+)?",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "basename\\/\\*[a-z0-9]{,6}\\*\\/\\(\\/\\*[a-z0-9]{,5}\\*\\/trim\\/\\*[a-z0-9]{,5}\\*\\/\\(\\/\\*[a-z0-9]{,5}\\*\\/",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native18,
    "def\\srun.{0,20}command\\s?=\\s?self\\.conn\\.readInt8\\(\\).{,75}upload.{,75}download.{,75}shell.{,75}execute",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "{%\\syoutube\\s(.{11,18})\\s%}", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "{\\s*[\\w.]+\\s*,", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
static ENTRIES: [support::Entry; 22usize] = [
    support::Entry {
        local: 0usize,
        index: 12002usize,
        id: "f7836f0677d3edff",
        pattern: "^\\h+\\s+refs/tags/(.+?)(?:\\^{})?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/git.rb",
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
            "regex parse error:\n    ^\\h+\\s+refs/tags/(.+?)(?:\\^{})?$\n     ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 12332usize,
        id: "4becc9fb6008a577",
        pattern: "^\\{\\{\\$NEXT\\}\\}\\h*\\R+\\h+\\S",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Minilla/Release/CheckChanges.pm",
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
            "regex parse error:\n    ^\\{\\{\\$NEXT\\}\\}\\h*\\R+\\h+\\S\n                   ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 12847usize,
        id: "a887d8b6884846ab",
        pattern: "^sig(hup|int|quit|ill|abrt|fpe|kill|segv|pipe|",
        engine: "PCRE",
        url: "https://github.com/cornet/ccze/blob/da40b194db910de610faccbabe559ed79c0b4411/src/ccze-wordcolor.c",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 46: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    ^sig(hup|int|quit|ill|abrt|fpe|kill|segv|pipe|\n        ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 10711usize,
        id: "40e54612750ee0fe",
        pattern: "^ETag: \"(\\h+)\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/utils/github.rb",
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
            "regex parse error:\n    ^ETag: \"(\\h+)\"\n             ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 12369usize,
        id: "2f7ba42c7018343a",
        pattern: "^a:([0-9]+):{(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/libs/upgradephp/upgrade.php",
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
            "regex parse error:\n    ^a:([0-9]+):{(.*)\n                 ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 12370usize,
        id: "3e5754a496d3d5b8",
        pattern: "^a:[0-9]+:{.*;}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
            "regex parse error:\n    ^a:[0-9]+:{.*;}$\n               ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 12966usize,
        id: "32810e4dcba7ed5b",
        pattern: "^{}(?:\\s+\\#.*)?\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/CPAN/Meta/YAML.pm",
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
            "regex parse error:\n    ^{}(?:\\s+\\#.*)?\\z\n      ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 13456usize,
        id: "663f9901518ee573",
        pattern: "if ?\\(\\$_POST\\[Submit\\]\\) ?{",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/Wshell_ChineseSpam.yar",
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
            "regex parse error:\n    if ?\\(\\$_POST\\[Submit\\]\\) ?{\n                               ^\nerror: unclosed counted repetition",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 13634usize,
        id: "57841b60d8866b34",
        pattern: "perl5 local::lib && eval \\$(perl -I ~",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo-Legacy/lib/Menlo/CLI/Compat.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 37: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    perl5 local::lib && eval \\$(perl -I ~\n                               ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 13867usize,
        id: "1e9073a7cd139946",
        pattern: "v(?<version>\\d",
        engine: "Perl Regexp",
        url: "https://github.com/beyondgrep/ack3/blob/48528db42f9b73f61b829842c4d6d0cb8fc54ced/dev/timings.pl",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 14: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    v(?<version>\\d\n     ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 13326usize,
        id: "856ba732761923c9",
        pattern: "git-svn-id:\\s+(.",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
            "regex parse error:\n    git-svn-id:\\s+(.\n                  ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 13376usize,
        id: "67d0c1d7d8714c8b",
        pattern: "https://(?:clips|player|www)\\.twitch\\.tv/(?:(?:embed\\?clip=|\\w+/clip/)|(?:\\?video=|videos/))(?<id>[a-zA-Z0-9-]{,100})(?:&[^$]+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/twitch_tag.rb",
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
            "regex parse error:\n    https://(?:clips|player|www)\\.twitch\\.tv/(?:(?:embed\\?clip=|\\w+/clip/)|(?:\\?video=|videos/))(?<id>[a-zA-Z0-9-]{,100})(?:&[^$]+)?\n                                                                                                                   ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 13405usize,
        id: "17f362d55a84f6a9",
        pattern: "https://speakerdeck\\.com/player/(?<id>\\w{,32})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/speakerdeck_tag.rb",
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
            "regex parse error:\n    https://speakerdeck\\.com/player/(?<id>\\w{,32})\n                                             ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 4926usize,
        id: "fd8a055549b31709",
        pattern: "L<(?:[^|>]+\\|)?\\K/",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/pod/buildtoc",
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
            "regex parse error:\n    L<(?:[^|>]+\\|)?\\K/\n                   ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 13415usize,
        id: "48e24938946fdb69",
        pattern: "https?://(?:open\\.spotify\\.com/)(?<type>track|artist|playlist|album|episode|show)/(?<id>\\w{,22})(?:\\?si=[\\w-]+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/spotify_tag.rb",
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
            "regex parse error:\n    https?://(?:open\\.spotify\\.com/)(?<type>track|artist|playlist|album|episode|show)/(?<id>\\w{,22})(?:\\?si=[\\w-]+)?\n                                                                                               ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 13418usize,
        id: "38265395ac37cceb",
        pattern: "https?://(?:www|app\\.)?(?:codesandbox\\.io/embed/)(?<id>[\\w-]{,60})(?:\\?)?(?<options>\\S+)?",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/codesandbox_tag.rb",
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
            "regex parse error:\n    https?://(?:www|app\\.)?(?:codesandbox\\.io/embed/)(?<id>[\\w-]{,60})(?:\\?)?(?<options>\\S+)?\n                                                                 ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 13099usize,
        id: "9c79b5639f1910e0",
        pattern: "basename\\/\\*[a-z0-9]{,6}\\*\\/\\(\\/\\*[a-z0-9]{,5}\\*\\/trim\\/\\*[a-z0-9]{,5}\\*\\/\\(\\/\\*[a-z0-9]{,5}\\*\\/",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_Drupalgeddon2_icos.yar",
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
            "regex parse error:\n    basename\\/\\*[a-z0-9]{,6}\\*\\/\\(\\/\\*[a-z0-9]{,5}\\*\\/trim\\/\\*[a-z0-9]{,5}\\*\\/\\(\\/\\*[a-z0-9]{,5}\\*\\/\n                         ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 13719usize,
        id: "4620e401a075adac",
        pattern: "scantime\\=([\\d\\.]",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/tools/sare-sa-stats.pl",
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
            "regex parse error:\n    scantime\\=([\\d\\.]\n              ^\nerror: unclosed group",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 13198usize,
        id: "6152dfc5c7f05fac",
        pattern: "def\\srun.{0,20}command\\s?=\\s?self\\.conn\\.readInt8\\(\\).{,75}upload.{,75}download.{,75}shell.{,75}execute",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_unc3886_virtualpita.yar",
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
            "regex parse error:\n    def\\srun.{0,20}command\\s?=\\s?self\\.conn\\.readInt8\\(\\).{,75}upload.{,75}download.{,75}shell.{,75}execute\n                                                           ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 13939usize,
        id: "47c76cfd3a9579cf",
        pattern: "{%\\syoutube\\s(.{11,18})\\s%}",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/feeds/assemble_article_markdown.rb",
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
            "regex parse error:\n    {%\\syoutube\\s(.{11,18})\\s%}\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 13946usize,
        id: "d29e332f8a365b62",
        pattern: "{\\s*[\\w.]+\\s*,",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/i18n/I18N.php",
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
            "regex parse error:\n    {\\s*[\\w.]+\\s*,\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 13953usize,
        id: "478d44bbc71932bb",
        pattern: "{id},-,DUP,*,\".join(\",\",map {\"p",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/lib/Smokeping.pm",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some("parse error at 31: expected ')'"),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    {id},-,DUP,*,\".join(\",\",map {\"p\n    ^\nerror: repetition operator missing expression",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_f7836f0677d3edff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F7836F0677D3EDFF,
        GROUP_NAME,
        "count_pcre_h_s_refs_tags_f7836f0677d3edff"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::space_run(args = (8usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::alternating(args = (10usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f7836f0677d3edff)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f7836f0677d3edff)]
    fn native_f7836f0677d3edff(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f7836f0677d3edff"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4becc9fb6008a577(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BECC9FB6008A577,
        GROUP_NAME,
        "count_pcre_next_h_r_h_4becc9fb6008a577"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::space_run(args = (8usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::alternating(args = (10usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4becc9fb6008a577)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4becc9fb6008a577)]
    fn native_4becc9fb6008a577(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4becc9fb6008a577"
        );
        std::hint::black_box(result)
    }
    fn setup_native_40e54612750ee0fe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_40E54612750EE0FE,
        GROUP_NAME,
        "count_pcre_etag_h_40e54612750ee0fe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::space_run(args = (8usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::alternating(args = (10usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_40e54612750ee0fe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_40e54612750ee0fe)]
    fn native_40e54612750ee0fe(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_40e54612750ee0fe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f7ba42c7018343a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F7BA42C7018343A,
        GROUP_NAME,
        "count_pcre_a_0_9_2f7ba42c7018343a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f7ba42c7018343a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f7ba42c7018343a)]
    fn native_2f7ba42c7018343a(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f7ba42c7018343a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3e5754a496d3d5b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3E5754A496D3D5B8,
        GROUP_NAME,
        "count_pcre_a_0_9_3e5754a496d3d5b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::space_run(args = (8usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::alternating(args = (10usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3e5754a496d3d5b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3e5754a496d3d5b8)]
    fn native_3e5754a496d3d5b8(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3e5754a496d3d5b8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32810e4dcba7ed5b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_32810E4DCBA7ED5B, GROUP_NAME, "count_pcre_s_z_32810e4dcba7ed5b")]
    #[bench::empty(args = (0usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::space_run(args = (8usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::alternating(args = (10usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32810e4dcba7ed5b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32810e4dcba7ed5b)]
    fn native_32810e4dcba7ed5b(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32810e4dcba7ed5b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_663f9901518ee573(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_663F9901518EE573,
        GROUP_NAME,
        "count_pcre_if_post_submit_663f9901518ee573"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_663f9901518ee573)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_663f9901518ee573)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_663f9901518ee573)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_663f9901518ee573)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_663f9901518ee573)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_663f9901518ee573)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_663f9901518ee573)]
    #[bench::zero_run(args = (7usize), setup = setup_native_663f9901518ee573)]
    #[bench::space_run(args = (8usize), setup = setup_native_663f9901518ee573)]
    #[bench::newline_run(args = (9usize), setup = setup_native_663f9901518ee573)]
    #[bench::alternating(args = (10usize), setup = setup_native_663f9901518ee573)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_663f9901518ee573)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_663f9901518ee573)]
    fn native_663f9901518ee573(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_663f9901518ee573"
        );
        std::hint::black_box(result)
    }
    fn setup_native_67d0c1d7d8714c8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_67D0C1D7D8714C8B,
        GROUP_NAME,
        "count_pcre_https_clips_player_www_67d0c1d7d8714c8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_67d0c1d7d8714c8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_67d0c1d7d8714c8b)]
    fn native_67d0c1d7d8714c8b(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_67d0c1d7d8714c8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_17f362d55a84f6a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_17F362D55A84F6A9,
        GROUP_NAME,
        "count_pcre_https_speakerdeck_com_player_17f362d55a84f6a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_17f362d55a84f6a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_17f362d55a84f6a9)]
    fn native_17f362d55a84f6a9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_17f362d55a84f6a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fd8a055549b31709(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_FD8A055549B31709, GROUP_NAME, "count_pcre_l_k_fd8a055549b31709")]
    #[bench::empty(args = (0usize), setup = setup_native_fd8a055549b31709)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fd8a055549b31709)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fd8a055549b31709)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fd8a055549b31709)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fd8a055549b31709)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fd8a055549b31709)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fd8a055549b31709)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fd8a055549b31709)]
    #[bench::space_run(args = (8usize), setup = setup_native_fd8a055549b31709)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fd8a055549b31709)]
    #[bench::alternating(args = (10usize), setup = setup_native_fd8a055549b31709)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fd8a055549b31709)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fd8a055549b31709)]
    fn native_fd8a055549b31709(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fd8a055549b31709"
        );
        std::hint::black_box(result)
    }
    fn setup_native_48e24938946fdb69(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_48E24938946FDB69,
        GROUP_NAME,
        "count_pcre_https_open_spotify_com_48e24938946fdb69"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_48e24938946fdb69)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_48e24938946fdb69)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_48e24938946fdb69)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_48e24938946fdb69)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_48e24938946fdb69)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_48e24938946fdb69)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_48e24938946fdb69)]
    #[bench::zero_run(args = (7usize), setup = setup_native_48e24938946fdb69)]
    #[bench::space_run(args = (8usize), setup = setup_native_48e24938946fdb69)]
    #[bench::newline_run(args = (9usize), setup = setup_native_48e24938946fdb69)]
    #[bench::alternating(args = (10usize), setup = setup_native_48e24938946fdb69)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_48e24938946fdb69)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_48e24938946fdb69)]
    fn native_48e24938946fdb69(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_48e24938946fdb69"
        );
        std::hint::black_box(result)
    }
    fn setup_native_38265395ac37cceb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_38265395AC37CCEB,
        GROUP_NAME,
        "count_pcre_https_www_app_codesandbox_38265395ac37cceb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_38265395ac37cceb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_38265395ac37cceb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_38265395ac37cceb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_38265395ac37cceb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_38265395ac37cceb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_38265395ac37cceb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_38265395ac37cceb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_38265395ac37cceb)]
    #[bench::space_run(args = (8usize), setup = setup_native_38265395ac37cceb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_38265395ac37cceb)]
    #[bench::alternating(args = (10usize), setup = setup_native_38265395ac37cceb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_38265395ac37cceb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_38265395ac37cceb)]
    fn native_38265395ac37cceb(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_38265395ac37cceb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9c79b5639f1910e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9C79B5639F1910E0,
        GROUP_NAME,
        "count_pcre_basename_a_z0_9_9c79b5639f1910e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9c79b5639f1910e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9c79b5639f1910e0)]
    fn native_9c79b5639f1910e0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9c79b5639f1910e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6152dfc5c7f05fac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6152DFC5C7F05FAC,
        GROUP_NAME,
        "count_pcre_def_srun_0_20_6152dfc5c7f05fac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::space_run(args = (8usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::alternating(args = (10usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6152dfc5c7f05fac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6152dfc5c7f05fac)]
    fn native_6152dfc5c7f05fac(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6152dfc5c7f05fac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_47c76cfd3a9579cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_47C76CFD3A9579CF,
        GROUP_NAME,
        "count_pcre_syoutube_s_11_18_47c76cfd3a9579cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_47c76cfd3a9579cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_47c76cfd3a9579cf)]
    fn native_47c76cfd3a9579cf(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_47c76cfd3a9579cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d29e332f8a365b62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D29E332F8A365B62,
        GROUP_NAME,
        "count_pcre_s_w_s_d29e332f8a365b62"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::space_run(args = (8usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::alternating(args = (10usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d29e332f8a365b62)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d29e332f8a365b62)]
    fn native_d29e332f8a365b62(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d29e332f8a365b62"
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
                criterion::BenchmarkId::new(NATIVE_F7836F0677D3EDFF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f7836f0677d3edff(regime);
                    bencher.iter(|| native_f7836f0677d3edff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BECC9FB6008A577.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4becc9fb6008a577(regime);
                    bencher.iter(|| native_4becc9fb6008a577(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_40E54612750EE0FE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_40e54612750ee0fe(regime);
                    bencher.iter(|| native_40e54612750ee0fe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F7BA42C7018343A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f7ba42c7018343a(regime);
                    bencher.iter(|| native_2f7ba42c7018343a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3E5754A496D3D5B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3e5754a496d3d5b8(regime);
                    bencher.iter(|| native_3e5754a496d3d5b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32810E4DCBA7ED5B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32810e4dcba7ed5b(regime);
                    bencher.iter(|| native_32810e4dcba7ed5b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_663F9901518EE573.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_663f9901518ee573(regime);
                    bencher.iter(|| native_663f9901518ee573(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_67D0C1D7D8714C8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_67d0c1d7d8714c8b(regime);
                    bencher.iter(|| native_67d0c1d7d8714c8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_17F362D55A84F6A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_17f362d55a84f6a9(regime);
                    bencher.iter(|| native_17f362d55a84f6a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FD8A055549B31709.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fd8a055549b31709(regime);
                    bencher.iter(|| native_fd8a055549b31709(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_48E24938946FDB69.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_48e24938946fdb69(regime);
                    bencher.iter(|| native_48e24938946fdb69(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_38265395AC37CCEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_38265395ac37cceb(regime);
                    bencher.iter(|| native_38265395ac37cceb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9C79B5639F1910E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9c79b5639f1910e0(regime);
                    bencher.iter(|| native_9c79b5639f1910e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6152DFC5C7F05FAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6152dfc5c7f05fac(regime);
                    bencher.iter(|| native_6152dfc5c7f05fac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_47C76CFD3A9579CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_47c76cfd3a9579cf(regime);
                    bencher.iter(|| native_47c76cfd3a9579cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D29E332F8A365B62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d29e332f8a365b62(regime);
                    bencher.iter(|| native_d29e332f8a365b62(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_F7836F0677D3EDFF , NATIVE_4BECC9FB6008A577 , NATIVE_40E54612750EE0FE , NATIVE_2F7BA42C7018343A , NATIVE_3E5754A496D3D5B8 , NATIVE_32810E4DCBA7ED5B , NATIVE_663F9901518EE573 , NATIVE_67D0C1D7D8714C8B , NATIVE_17F362D55A84F6A9 , NATIVE_FD8A055549B31709 , NATIVE_48E24938946FDB69 , NATIVE_38265395AC37CCEB , NATIVE_9C79B5639F1910E0 , NATIVE_6152DFC5C7F05FAC , NATIVE_47C76CFD3A9579CF , NATIVE_D29E332F8A365B62] , } , } ,);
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
