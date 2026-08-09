//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_backreference_000";
regexity::regex!(Native0, " (<([%&]) .*? \\2>) ", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, " \\A ( [\"'] ) ( .*? ) \\1 \\z ", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, " src=(['\"])(.*?)\\1", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "( target=(['\"])(.*?)\\2)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, "((['\"])[^\\2]*\\2)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "(=\\?[^?]+\\?[Qq]\\?)([^?]+)\\?=\\1([^?]+)\\?=",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "(?i:^\\s*(create(?:\\s+or\\s+replace)?)\\s+(aggregate|conversion|database|domain|function|group|(unique\\s+)?index|language|operator class|operator|rule|schema|sequence|table|tablespace|trigger|type|user|view)\\s+)(['\"`]?)(\\w+)\\4",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "([\"'])\\s*((?:SELECT|SHOW|UPDATE|INSERT|DELETE|CREATE|ALTER|DROP)\\b.*?)\\1",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "(['\"]).*?(\\1|\\z)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "(['\"])encoding\\1\\s*=>\\s*(['\"])utf8(?:mb3|mb4)?\\2",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "([[:space:]]*(`{3,}|~{3,}))[\\s\\S]*?\\2|`{2}.+?`{2}|`{1}.+?`{1}",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(\\\"?)-I\\$\\(PERL_LIB\\)\\1", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Native12,
    "(`+)([^`\\n]*?(?:`(?!\\1)[^`\\n]*?)*)\\1",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(~{3}|`{3}|`{2}|`)[\\s\\S]*?\\1", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "<((style|script))[^>]*>(.*?)</\\1>",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Native15, "<([A-Za-z0-9_]+)>(.*?)</\\1>", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "<([A-Za-z0-9_]+)\\s+esc=[\"']1[\"']>(.*?)</\\1>",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "<(script|style)[^>]*?>.*?</\\1>", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "<(script|style|svg|math).*?<\\/\\1>",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "<(head|title|style|script)[^>]*>.*?<\\/\\1>",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "<a\\s+[^>]*href=(['\"])(.*?)\\1", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Native21,
    "[^a-z0-9>]+[a-z0-9]+=([\\'\"]).*?\\1",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "\\$([a-zA-Z_][a-zA-Z0-9_]*)|\\${\\g<1>}|%\\g<1>%",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "\\$(\\w+)|\\$\\{\\g<1>\\}|%\\g<1>%",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Native24, "\\A(['\"])(.*)\\1\\z", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "\\A[0-9a-f]{2}(?<delimiter>[:-])([0-9a-f]{2}(?P=delimiter)){4}[0-9a-f]{2}\\z",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "\\Ahttps://repo1?\\.maven\\.(?:apache\\.)?org/maven2/(.+)/([^/]+)/([^/]+)/\\2-\\3[.-][^/]+\\z",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "\\Ahttps://search\\.maven\\.org/remotecontent\\?filepath=(.+)/([^/]+)/([^/]+)/\\2-\\3[.-][^/]+\\z",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "\\s*[a-z\\-]+\\s*=\\s*(\\042|\\047)([^\\1]*?)\\1",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "^(!)?([^a-zA-Z0-9\\\\]).+?\\2[ims]?$",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^(\"|').*(\\1)$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^('?)(.*?)\\1(?:,(\\d+))?$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 100usize,
        id: "ad7bb80d7683060b",
        pattern: " (<([%&]) .*? \\2>) ",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/I18N/Extract.pm",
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
            "regex parse error:\n     (<([%&]) .*? \\2>) \n                  ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 175usize,
        id: "85639c0af77d8721",
        pattern: " \\A ( [\"'] ) ( .*? ) \\1 \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
            "regex parse error:\n     \\A ( [\"'] ) ( .*? ) \\1 \\z \n                         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 243usize,
        id: "e25cbbd829300863",
        pattern: " src=(['\"])(.*?)\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/embed.php",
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
            "regex parse error:\n     src=(['\"])(.*?)\\1\n                    ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 496usize,
        id: "62744172adb806d8",
        pattern: "( target=(['\"])(.*?)\\2)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    ( target=(['\"])(.*?)\\2)\n                        ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 581usize,
        id: "983a322533e34ec2",
        pattern: "((['\"])[^\\2]*\\2)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Installer/YamlUpdater.php",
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
            "regex parse error:\n    ((['\"])[^\\2]*\\2)\n             ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 823usize,
        id: "b5e0d7d5add70cf7",
        pattern: "(=\\?[^?]+\\?[Qq]\\?)([^?]+)\\?=\\1([^?]+)\\?=",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/I18N.pm",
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
            "regex parse error:\n    (=\\?[^?]+\\?[Qq]\\?)([^?]+)\\?=\\1([^?]+)\\?=\n                                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 1612usize,
        id: "9612eddafc78f4b9",
        pattern: "(?i:^\\s*(create(?:\\s+or\\s+replace)?)\\s+(aggregate|conversion|database|domain|function|group|(unique\\s+)?index|language|operator class|operator|rule|schema|sequence|table|tablespace|trigger|type|user|view)\\s+)(['\"`]?)(\\w+)\\4",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
            "regex parse error:\n    (?i:^\\s*(create(?:\\s+or\\s+replace)?)\\s+(aggregate|conversion|database|domain|function|group|(unique\\s+)?index|language|operator class|operator|rule|schema|sequence|table|tablespace|trigger|type|user|view)\\s+)(['\"`]?)(\\w+)\\4\n                                                                                                                                                                                                                                 ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 2282usize,
        id: "458b83468bfc32aa",
        pattern: "([\"'])\\s*((?:SELECT|SHOW|UPDATE|INSERT|DELETE|CREATE|ALTER|DROP)\\b.*?)\\1",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/check_sql_linter.pl",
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
            "regex parse error:\n    ([\"'])\\s*((?:SELECT|SHOW|UPDATE|INSERT|DELETE|CREATE|ALTER|DROP)\\b.*?)\\1\n                                                                          ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 2285usize,
        id: "eb04655266a1d76e",
        pattern: "(['\"]).*?(\\1|\\z)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Win32/ShellQuote.pm",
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
            "regex parse error:\n    (['\"]).*?(\\1|\\z)\n              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 2286usize,
        id: "14057019d4268623",
        pattern: "(['\"])encoding\\1\\s*=>\\s*(['\"])utf8(?:mb3|mb4)?\\2",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/AppModel.php",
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
            "regex parse error:\n    (['\"])encoding\\1\\s*=>\\s*(['\"])utf8(?:mb3|mb4)?\\2\n                  ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 2386usize,
        id: "548a20b3d90b9270",
        pattern: "([[:space:]]*(`{3,}|~{3,}))[\\s\\S]*?\\2|`{2}.+?`{2}|`{1}.+?`{1}",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
            "regex parse error:\n    ([[:space:]]*(`{3,}|~{3,}))[\\s\\S]*?\\2|`{2}.+?`{2}|`{1}.+?`{1}\n                                       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 2578usize,
        id: "7697828e643a564e",
        pattern: "(\\\"?)-I\\$\\(PERL_LIB\\)\\1",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install/Makefile.pm",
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
            "regex parse error:\n    (\\\"?)-I\\$\\(PERL_LIB\\)\\1\n                         ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 2988usize,
        id: "9385c10879a0518b",
        pattern: "(`+)([^`\\n]*?(?:`(?!\\1)[^`\\n]*?)*)\\1",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
            "regex parse error:\n    (`+)([^`\\n]*?(?:`(?!\\1)[^`\\n]*?)*)\\1\n                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 3259usize,
        id: "de3b6ae3bad443fa",
        pattern: "(~{3}|`{3}|`{2}|`)[\\s\\S]*?\\1",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
            "regex parse error:\n    (~{3}|`{3}|`{2}|`)[\\s\\S]*?\\1\n                              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 4239usize,
        id: "d9a5a6ee00a400c5",
        pattern: "<((style|script))[^>]*>(.*?)</\\1>",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/mail/BaseMailer.php",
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
            "regex parse error:\n    <((style|script))[^>]*>(.*?)</\\1>\n                                  ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 4249usize,
        id: "083d53207f4c9f82",
        pattern: "<([A-Za-z0-9_]+)>(.*?)</\\1>",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/list-bad-rules",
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
            "regex parse error:\n    <([A-Za-z0-9_]+)>(.*?)</\\1>\n                            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 4250usize,
        id: "4bd1a90435b0ffeb",
        pattern: "<([A-Za-z0-9_]+)\\s+esc=[\"']1[\"']>(.*?)</\\1>",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/list-bad-rules",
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
            "regex parse error:\n    <([A-Za-z0-9_]+)\\s+esc=[\"']1[\"']>(.*?)</\\1>\n                                            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 4273usize,
        id: "3180cd62288aa06a",
        pattern: "<(script|style)[^>]*?>.*?</\\1>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    <(script|style)[^>]*?>.*?</\\1>\n                               ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 4274usize,
        id: "d04aae4f219a3471",
        pattern: "<(script|style|svg|math).*?<\\/\\1>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    <(script|style|svg|math).*?<\\/\\1>\n                                  ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 4268usize,
        id: "3b4813a7b9eb2e2f",
        pattern: "<(head|title|style|script)[^>]*>.*?<\\/\\1>",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
            "regex parse error:\n    <(head|title|style|script)[^>]*>.*?<\\/\\1>\n                                          ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 4363usize,
        id: "e20e5406af26e7db",
        pattern: "<a\\s+[^>]*href=(['\"])(.*?)\\1",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/spam/handler.rb",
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
            "regex parse error:\n    <a\\s+[^>]*href=(['\"])(.*?)\\1\n                              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 6060usize,
        id: "20e44bab5e3a184c",
        pattern: "[^a-z0-9>]+[a-z0-9]+=([\\'\"]).*?\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
            "regex parse error:\n    [^a-z0-9>]+[a-z0-9]+=([\\'\"]).*?\\1\n                                   ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 6257usize,
        id: "1e86653d3f3a57ce",
        pattern: "\\$([a-zA-Z_][a-zA-Z0-9_]*)|\\${\\g<1>}|%\\g<1>%",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/expand_variables.rb",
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
            "regex parse error:\n    \\$([a-zA-Z_][a-zA-Z0-9_]*)|\\${\\g<1>}|%\\g<1>%\n                                  ^\nerror: repetition quantifier expects a valid decimal",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 6261usize,
        id: "eac037fb2afff3be",
        pattern: "\\$(\\w+)|\\$\\{\\g<1>\\}|%\\g<1>%",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/railties/lib/rails/generators/app_base.rb",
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
            "regex parse error:\n    \\$(\\w+)|\\$\\{\\g<1>\\}|%\\g<1>%\n                ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 7025usize,
        id: "7b48ea3dfd0b5dba",
        pattern: "\\A(['\"])(.*)\\1\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Env.php",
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
            "regex parse error:\n    \\A(['\"])(.*)\\1\\z\n                ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 7105usize,
        id: "1c89fb1725657d01",
        pattern: "\\A[0-9a-f]{2}(?<delimiter>[:-])([0-9a-f]{2}(?P=delimiter)){4}[0-9a-f]{2}\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
            "regex parse error:\n    \\A[0-9a-f]{2}(?<delimiter>[:-])([0-9a-f]{2}(?P=delimiter)){4}[0-9a-f]{2}\\z\n                                                 ^\nerror: unrecognized flag",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 7235usize,
        id: "006c232b4c2c0b14",
        pattern: "\\Ahttps://repo1?\\.maven\\.(?:apache\\.)?org/maven2/(.+)/([^/]+)/([^/]+)/\\2-\\3[.-][^/]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
            "regex parse error:\n    \\Ahttps://repo1?\\.maven\\.(?:apache\\.)?org/maven2/(.+)/([^/]+)/([^/]+)/\\2-\\3[.-][^/]+\\z\n                                                                          ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 7238usize,
        id: "743d6a713b484fc1",
        pattern: "\\Ahttps://search\\.maven\\.org/remotecontent\\?filepath=(.+)/([^/]+)/([^/]+)/\\2-\\3[.-][^/]+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
            "regex parse error:\n    \\Ahttps://search\\.maven\\.org/remotecontent\\?filepath=(.+)/([^/]+)/([^/]+)/\\2-\\3[.-][^/]+\\z\n                                                                              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 8247usize,
        id: "7ef8b5ef0d563eb7",
        pattern: "\\s*[a-z\\-]+\\s*=\\s*(\\042|\\047)([^\\1]*?)\\1",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
            "regex parse error:\n    \\s*[a-z\\-]+\\s*=\\s*(\\042|\\047)([^\\1]*?)\\1\n                       ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 8731usize,
        id: "7641d8d75317490b",
        pattern: "^(!)?([^a-zA-Z0-9\\\\]).+?\\2[ims]?$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/e2e/bug13425/plugins/oepnvMobilePlugin/lib/mobileService/MobileServiceApi.php",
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
            "regex parse error:\n    ^(!)?([^a-zA-Z0-9\\\\]).+?\\2[ims]?$\n                            ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 8738usize,
        id: "d3266a47a2e2a329",
        pattern: "^(\"|').*(\\1)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-json.php",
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
            "regex parse error:\n    ^(\"|').*(\\1)$\n             ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 8750usize,
        id: "d5d939fb78b7892c",
        pattern: "^('?)(.*?)\\1(?:,(\\d+))?$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/InsertEdit.php",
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
            "regex parse error:\n    ^('?)(.*?)\\1(?:,(\\d+))?$\n              ^^\nerror: backreferences are not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_ad7bb80d7683060b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_AD7BB80D7683060B, GROUP_NAME, "count_pcre_2_ad7bb80d7683060b")]
    #[bench::empty(args = (0usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::space_run(args = (8usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::alternating(args = (10usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ad7bb80d7683060b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ad7bb80d7683060b)]
    fn native_ad7bb80d7683060b(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ad7bb80d7683060b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_85639c0af77d8721(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_85639C0AF77D8721,
        GROUP_NAME,
        "count_pcre_a_1_z_85639c0af77d8721"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_85639c0af77d8721)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_85639c0af77d8721)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_85639c0af77d8721)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_85639c0af77d8721)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_85639c0af77d8721)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_85639c0af77d8721)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_85639c0af77d8721)]
    #[bench::zero_run(args = (7usize), setup = setup_native_85639c0af77d8721)]
    #[bench::space_run(args = (8usize), setup = setup_native_85639c0af77d8721)]
    #[bench::newline_run(args = (9usize), setup = setup_native_85639c0af77d8721)]
    #[bench::alternating(args = (10usize), setup = setup_native_85639c0af77d8721)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_85639c0af77d8721)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_85639c0af77d8721)]
    fn native_85639c0af77d8721(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_85639c0af77d8721"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e25cbbd829300863(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E25CBBD829300863,
        GROUP_NAME,
        "count_pcre_src_1_e25cbbd829300863"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e25cbbd829300863)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e25cbbd829300863)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e25cbbd829300863)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e25cbbd829300863)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e25cbbd829300863)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e25cbbd829300863)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e25cbbd829300863)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e25cbbd829300863)]
    #[bench::space_run(args = (8usize), setup = setup_native_e25cbbd829300863)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e25cbbd829300863)]
    #[bench::alternating(args = (10usize), setup = setup_native_e25cbbd829300863)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e25cbbd829300863)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e25cbbd829300863)]
    fn native_e25cbbd829300863(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e25cbbd829300863"
        );
        std::hint::black_box(result)
    }
    fn setup_native_62744172adb806d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_62744172ADB806D8,
        GROUP_NAME,
        "count_pcre_target_2_62744172adb806d8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_62744172adb806d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_62744172adb806d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_62744172adb806d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_62744172adb806d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_62744172adb806d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_62744172adb806d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_62744172adb806d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_62744172adb806d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_62744172adb806d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_62744172adb806d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_62744172adb806d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_62744172adb806d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_62744172adb806d8)]
    fn native_62744172adb806d8(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_62744172adb806d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_983a322533e34ec2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_983A322533E34EC2, GROUP_NAME, "count_pcre_2_2_983a322533e34ec2")]
    #[bench::empty(args = (0usize), setup = setup_native_983a322533e34ec2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_983a322533e34ec2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_983a322533e34ec2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_983a322533e34ec2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_983a322533e34ec2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_983a322533e34ec2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_983a322533e34ec2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_983a322533e34ec2)]
    #[bench::space_run(args = (8usize), setup = setup_native_983a322533e34ec2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_983a322533e34ec2)]
    #[bench::alternating(args = (10usize), setup = setup_native_983a322533e34ec2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_983a322533e34ec2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_983a322533e34ec2)]
    fn native_983a322533e34ec2(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_983a322533e34ec2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5e0d7d5add70cf7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5E0D7D5ADD70CF7,
        GROUP_NAME,
        "count_pcre_qq_1_b5e0d7d5add70cf7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5e0d7d5add70cf7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5e0d7d5add70cf7)]
    fn native_b5e0d7d5add70cf7(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5e0d7d5add70cf7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9612eddafc78f4b9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9612EDDAFC78F4B9,
        GROUP_NAME,
        "count_pcre_i_s_create_s_9612eddafc78f4b9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::space_run(args = (8usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::alternating(args = (10usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9612eddafc78f4b9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9612eddafc78f4b9)]
    fn native_9612eddafc78f4b9(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9612eddafc78f4b9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_458b83468bfc32aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_458B83468BFC32AA,
        GROUP_NAME,
        "count_pcre_s_select_show_update_458b83468bfc32aa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::space_run(args = (8usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::alternating(args = (10usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_458b83468bfc32aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_458b83468bfc32aa)]
    fn native_458b83468bfc32aa(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_458b83468bfc32aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eb04655266a1d76e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_EB04655266A1D76E, GROUP_NAME, "count_pcre_1_z_eb04655266a1d76e")]
    #[bench::empty(args = (0usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::space_run(args = (8usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::alternating(args = (10usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eb04655266a1d76e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eb04655266a1d76e)]
    fn native_eb04655266a1d76e(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eb04655266a1d76e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14057019d4268623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14057019D4268623,
        GROUP_NAME,
        "count_pcre_encoding_1_s_s_14057019d4268623"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14057019d4268623)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14057019d4268623)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14057019d4268623)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14057019d4268623)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14057019d4268623)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14057019d4268623)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14057019d4268623)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14057019d4268623)]
    #[bench::space_run(args = (8usize), setup = setup_native_14057019d4268623)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14057019d4268623)]
    #[bench::alternating(args = (10usize), setup = setup_native_14057019d4268623)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14057019d4268623)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14057019d4268623)]
    fn native_14057019d4268623(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14057019d4268623"
        );
        std::hint::black_box(result)
    }
    fn setup_native_548a20b3d90b9270(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_548A20B3D90B9270,
        GROUP_NAME,
        "count_pcre_space_3_3_s_548a20b3d90b9270"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::zero_run(args = (7usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::space_run(args = (8usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::newline_run(args = (9usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::alternating(args = (10usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_548a20b3d90b9270)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_548a20b3d90b9270)]
    fn native_548a20b3d90b9270(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_548a20b3d90b9270"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7697828e643a564e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7697828E643A564E,
        GROUP_NAME,
        "count_pcre_i_perl_lib_1_7697828e643a564e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7697828e643a564e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7697828e643a564e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7697828e643a564e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7697828e643a564e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7697828e643a564e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7697828e643a564e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7697828e643a564e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7697828e643a564e)]
    #[bench::space_run(args = (8usize), setup = setup_native_7697828e643a564e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7697828e643a564e)]
    #[bench::alternating(args = (10usize), setup = setup_native_7697828e643a564e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7697828e643a564e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7697828e643a564e)]
    fn native_7697828e643a564e(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7697828e643a564e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9385c10879a0518b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9385C10879A0518B,
        GROUP_NAME,
        "count_pcre_n_1_n_1_9385c10879a0518b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9385c10879a0518b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9385c10879a0518b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9385c10879a0518b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9385c10879a0518b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9385c10879a0518b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9385c10879a0518b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9385c10879a0518b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9385c10879a0518b)]
    #[bench::space_run(args = (8usize), setup = setup_native_9385c10879a0518b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9385c10879a0518b)]
    #[bench::alternating(args = (10usize), setup = setup_native_9385c10879a0518b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9385c10879a0518b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9385c10879a0518b)]
    fn native_9385c10879a0518b(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9385c10879a0518b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_de3b6ae3bad443fa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DE3B6AE3BAD443FA,
        GROUP_NAME,
        "count_pcre_3_3_2_s_de3b6ae3bad443fa"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::zero_run(args = (7usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::space_run(args = (8usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::newline_run(args = (9usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::alternating(args = (10usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_de3b6ae3bad443fa)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_de3b6ae3bad443fa)]
    fn native_de3b6ae3bad443fa(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_de3b6ae3bad443fa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9a5a6ee00a400c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D9A5A6EE00A400C5,
        GROUP_NAME,
        "count_pcre_style_script_1_d9a5a6ee00a400c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9a5a6ee00a400c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9a5a6ee00a400c5)]
    fn native_d9a5a6ee00a400c5(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9a5a6ee00a400c5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_083d53207f4c9f82(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_083D53207F4C9F82,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_083d53207f4c9f82"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::zero_run(args = (7usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::space_run(args = (8usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::newline_run(args = (9usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::alternating(args = (10usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_083d53207f4c9f82)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_083d53207f4c9f82)]
    fn native_083d53207f4c9f82(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_083d53207f4c9f82"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4bd1a90435b0ffeb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4BD1A90435B0FFEB,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_4bd1a90435b0ffeb"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::space_run(args = (8usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::alternating(args = (10usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4bd1a90435b0ffeb)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4bd1a90435b0ffeb)]
    fn native_4bd1a90435b0ffeb(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4bd1a90435b0ffeb"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3180cd62288aa06a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3180CD62288AA06A,
        GROUP_NAME,
        "count_pcre_script_style_1_3180cd62288aa06a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::space_run(args = (8usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::alternating(args = (10usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3180cd62288aa06a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3180cd62288aa06a)]
    fn native_3180cd62288aa06a(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3180cd62288aa06a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d04aae4f219a3471(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D04AAE4F219A3471,
        GROUP_NAME,
        "count_pcre_script_style_svg_math_d04aae4f219a3471"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::space_run(args = (8usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::alternating(args = (10usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d04aae4f219a3471)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d04aae4f219a3471)]
    fn native_d04aae4f219a3471(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d04aae4f219a3471"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3b4813a7b9eb2e2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3B4813A7B9EB2E2F,
        GROUP_NAME,
        "count_pcre_head_title_style_script_3b4813a7b9eb2e2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::space_run(args = (8usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::alternating(args = (10usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3b4813a7b9eb2e2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3b4813a7b9eb2e2f)]
    fn native_3b4813a7b9eb2e2f(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3b4813a7b9eb2e2f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e20e5406af26e7db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E20E5406AF26E7DB,
        GROUP_NAME,
        "count_pcre_a_s_href_1_e20e5406af26e7db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::space_run(args = (8usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::alternating(args = (10usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e20e5406af26e7db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e20e5406af26e7db)]
    fn native_e20e5406af26e7db(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e20e5406af26e7db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20e44bab5e3a184c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20E44BAB5E3A184C,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_20e44bab5e3a184c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::space_run(args = (8usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::alternating(args = (10usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20e44bab5e3a184c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20e44bab5e3a184c)]
    fn native_20e44bab5e3a184c(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20e44bab5e3a184c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1e86653d3f3a57ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1E86653D3F3A57CE,
        GROUP_NAME,
        "count_pcre_a_za_z_a_1e86653d3f3a57ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1e86653d3f3a57ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1e86653d3f3a57ce)]
    fn native_1e86653d3f3a57ce(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1e86653d3f3a57ce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eac037fb2afff3be(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAC037FB2AFFF3BE,
        GROUP_NAME,
        "count_pcre_w_g_1_g_eac037fb2afff3be"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::space_run(args = (8usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::alternating(args = (10usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eac037fb2afff3be)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eac037fb2afff3be)]
    fn native_eac037fb2afff3be(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eac037fb2afff3be"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b48ea3dfd0b5dba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B48EA3DFD0B5DBA,
        GROUP_NAME,
        "count_pcre_a_1_z_7b48ea3dfd0b5dba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b48ea3dfd0b5dba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b48ea3dfd0b5dba)]
    fn native_7b48ea3dfd0b5dba(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b48ea3dfd0b5dba"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1c89fb1725657d01(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1C89FB1725657D01,
        GROUP_NAME,
        "count_pcre_a_0_9a_f_1c89fb1725657d01"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::space_run(args = (8usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::alternating(args = (10usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1c89fb1725657d01)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1c89fb1725657d01)]
    fn native_1c89fb1725657d01(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1c89fb1725657d01"
        );
        std::hint::black_box(result)
    }
    fn setup_native_006c232b4c2c0b14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_006C232B4C2C0B14,
        GROUP_NAME,
        "count_pcre_ahttps_repo1_maven_apache_006c232b4c2c0b14"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::zero_run(args = (7usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::space_run(args = (8usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::newline_run(args = (9usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::alternating(args = (10usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_006c232b4c2c0b14)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_006c232b4c2c0b14)]
    fn native_006c232b4c2c0b14(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_006c232b4c2c0b14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_743d6a713b484fc1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_743D6A713B484FC1,
        GROUP_NAME,
        "count_pcre_ahttps_search_maven_org_743d6a713b484fc1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::space_run(args = (8usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::alternating(args = (10usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_743d6a713b484fc1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_743d6a713b484fc1)]
    fn native_743d6a713b484fc1(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_743d6a713b484fc1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7ef8b5ef0d563eb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EF8B5EF0D563EB7,
        GROUP_NAME,
        "count_pcre_s_a_z_s_7ef8b5ef0d563eb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7ef8b5ef0d563eb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7ef8b5ef0d563eb7)]
    fn native_7ef8b5ef0d563eb7(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7ef8b5ef0d563eb7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7641d8d75317490b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7641D8D75317490B,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_7641d8d75317490b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7641d8d75317490b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7641d8d75317490b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7641d8d75317490b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7641d8d75317490b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7641d8d75317490b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7641d8d75317490b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7641d8d75317490b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7641d8d75317490b)]
    #[bench::space_run(args = (8usize), setup = setup_native_7641d8d75317490b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7641d8d75317490b)]
    #[bench::alternating(args = (10usize), setup = setup_native_7641d8d75317490b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7641d8d75317490b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7641d8d75317490b)]
    fn native_7641d8d75317490b(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7641d8d75317490b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d3266a47a2e2a329(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D3266A47A2E2A329, GROUP_NAME, "count_pcre_1_d3266a47a2e2a329")]
    #[bench::empty(args = (0usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::space_run(args = (8usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::alternating(args = (10usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d3266a47a2e2a329)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d3266a47a2e2a329)]
    fn native_d3266a47a2e2a329(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d3266a47a2e2a329"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5d939fb78b7892c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D5D939FB78B7892C, GROUP_NAME, "count_pcre_1_d_d5d939fb78b7892c")]
    #[bench::empty(args = (0usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5d939fb78b7892c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5d939fb78b7892c)]
    fn native_d5d939fb78b7892c(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5d939fb78b7892c"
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
                criterion::BenchmarkId::new(NATIVE_AD7BB80D7683060B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ad7bb80d7683060b(regime);
                    bencher.iter(|| native_ad7bb80d7683060b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_85639C0AF77D8721.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_85639c0af77d8721(regime);
                    bencher.iter(|| native_85639c0af77d8721(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E25CBBD829300863.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e25cbbd829300863(regime);
                    bencher.iter(|| native_e25cbbd829300863(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_62744172ADB806D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_62744172adb806d8(regime);
                    bencher.iter(|| native_62744172adb806d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_983A322533E34EC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_983a322533e34ec2(regime);
                    bencher.iter(|| native_983a322533e34ec2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5E0D7D5ADD70CF7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5e0d7d5add70cf7(regime);
                    bencher.iter(|| native_b5e0d7d5add70cf7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9612EDDAFC78F4B9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9612eddafc78f4b9(regime);
                    bencher.iter(|| native_9612eddafc78f4b9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_458B83468BFC32AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_458b83468bfc32aa(regime);
                    bencher.iter(|| native_458b83468bfc32aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EB04655266A1D76E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eb04655266a1d76e(regime);
                    bencher.iter(|| native_eb04655266a1d76e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14057019D4268623.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14057019d4268623(regime);
                    bencher.iter(|| native_14057019d4268623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_548A20B3D90B9270.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_548a20b3d90b9270(regime);
                    bencher.iter(|| native_548a20b3d90b9270(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7697828E643A564E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7697828e643a564e(regime);
                    bencher.iter(|| native_7697828e643a564e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9385C10879A0518B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9385c10879a0518b(regime);
                    bencher.iter(|| native_9385c10879a0518b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DE3B6AE3BAD443FA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_de3b6ae3bad443fa(regime);
                    bencher.iter(|| native_de3b6ae3bad443fa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9A5A6EE00A400C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9a5a6ee00a400c5(regime);
                    bencher.iter(|| native_d9a5a6ee00a400c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_083D53207F4C9F82.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_083d53207f4c9f82(regime);
                    bencher.iter(|| native_083d53207f4c9f82(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4BD1A90435B0FFEB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4bd1a90435b0ffeb(regime);
                    bencher.iter(|| native_4bd1a90435b0ffeb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3180CD62288AA06A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3180cd62288aa06a(regime);
                    bencher.iter(|| native_3180cd62288aa06a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D04AAE4F219A3471.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d04aae4f219a3471(regime);
                    bencher.iter(|| native_d04aae4f219a3471(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3B4813A7B9EB2E2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3b4813a7b9eb2e2f(regime);
                    bencher.iter(|| native_3b4813a7b9eb2e2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E20E5406AF26E7DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e20e5406af26e7db(regime);
                    bencher.iter(|| native_e20e5406af26e7db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20E44BAB5E3A184C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20e44bab5e3a184c(regime);
                    bencher.iter(|| native_20e44bab5e3a184c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1E86653D3F3A57CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1e86653d3f3a57ce(regime);
                    bencher.iter(|| native_1e86653d3f3a57ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAC037FB2AFFF3BE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eac037fb2afff3be(regime);
                    bencher.iter(|| native_eac037fb2afff3be(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B48EA3DFD0B5DBA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b48ea3dfd0b5dba(regime);
                    bencher.iter(|| native_7b48ea3dfd0b5dba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1C89FB1725657D01.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1c89fb1725657d01(regime);
                    bencher.iter(|| native_1c89fb1725657d01(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_006C232B4C2C0B14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_006c232b4c2c0b14(regime);
                    bencher.iter(|| native_006c232b4c2c0b14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_743D6A713B484FC1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_743d6a713b484fc1(regime);
                    bencher.iter(|| native_743d6a713b484fc1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EF8B5EF0D563EB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7ef8b5ef0d563eb7(regime);
                    bencher.iter(|| native_7ef8b5ef0d563eb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7641D8D75317490B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7641d8d75317490b(regime);
                    bencher.iter(|| native_7641d8d75317490b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D3266A47A2E2A329.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d3266a47a2e2a329(regime);
                    bencher.iter(|| native_d3266a47a2e2a329(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5D939FB78B7892C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5d939fb78b7892c(regime);
                    bencher.iter(|| native_d5d939fb78b7892c(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_AD7BB80D7683060B , NATIVE_85639C0AF77D8721 , NATIVE_E25CBBD829300863 , NATIVE_62744172ADB806D8 , NATIVE_983A322533E34EC2 , NATIVE_B5E0D7D5ADD70CF7 , NATIVE_9612EDDAFC78F4B9 , NATIVE_458B83468BFC32AA , NATIVE_EB04655266A1D76E , NATIVE_14057019D4268623 , NATIVE_548A20B3D90B9270 , NATIVE_7697828E643A564E , NATIVE_9385C10879A0518B , NATIVE_DE3B6AE3BAD443FA , NATIVE_D9A5A6EE00A400C5 , NATIVE_083D53207F4C9F82 , NATIVE_4BD1A90435B0FFEB , NATIVE_3180CD62288AA06A , NATIVE_D04AAE4F219A3471 , NATIVE_3B4813A7B9EB2E2F , NATIVE_E20E5406AF26E7DB , NATIVE_20E44BAB5E3A184C , NATIVE_1E86653D3F3A57CE , NATIVE_EAC037FB2AFFF3BE , NATIVE_7B48EA3DFD0B5DBA , NATIVE_1C89FB1725657D01 , NATIVE_006C232B4C2C0B14 , NATIVE_743D6A713B484FC1 , NATIVE_7EF8B5EF0D563EB7 , NATIVE_7641D8D75317490B , NATIVE_D3266A47A2E2A329 , NATIVE_D5D939FB78B7892C] , } , } ,);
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
