//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookbehind_000";
regexity::regex!(
    Native0,
    "\".*?(\"|$)|((?<=[\\t \",+])|^)[^\\t \",+]+",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Native1, "%=|\\+=|-=|\\*=|(?<!\\()/=", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "%\\{(?:[^\"\\}]|(?<!\\\\)\"(?:\\\\\"|[^\"])*(?<!\\\\)\")+\\}",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "((?<!@)@)\\b(\\w+)\\b", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "((?<!~)(?:~~)*)\\[([A-Za-z#*]\\w*),([^\\]]+)\\]",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "((?<!~)(?:~~)*)\\[_([1-9]\\d*|\\*)\\]",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, "((?<!~)(?:~~)*)\\[_(\\d+)\\]", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "((http|https)://[^\\s>]{1,300})(?<!\\?|!|\\.|,|:)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "(?:(?<=-F|-I|-L|-isystem)|(?<![a-zA-Z0-9]))",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "(?<!%)%(?:\\d+\\$?)?s", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Native10, "(?<!%)%([^%]+)%", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "(?<!&)(?<!\\[)#(\\d+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "(?<!')'(.*?[^'])'(?!')", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Native13, "(?<!')'.*?[^']'(?!')", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(?<!-)(src|background)=[\"'](.*)[\"']",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "(?<!.)(i?(?:8|16|nt|64|128)|u?(?:16|32|64|128)|f?(?:32|64))(?=\\s*\\()",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Native16, "(?<!<br />)\\s*\\n", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "(?<!@)@php(.*?)@endphp", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Native18,
    "(?<!@)@verbatim(\\s*)(.*?)@endverbatim",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "(?<![\"'])\\b(True|False|Null)\\b(?![\"'])",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native23,
    "(?<![\\w.|])([a-zA-Z_]\\w*)\\s*\\(",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(?<![\\w@./])(www\\.[\\w-]+(?:\\.[\\w-]+)+(?:[/?#][^\\s<]*)?|[\\w.+-]+@[\\w-]+(?:\\.[\\w-]+)+)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(?<![\\w\\d.])\\d+(?![pPeE.0-9])", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Native26,
    "(?<![\\w\\d.])\\d+(\\.\\d+)?([eE]-?\\d*)?",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(?<![\\w\\d.])0[xX][0-9A-Fa-f]+(?![pPeE.0-9])",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "(?<![\\w\\d.])0[xX][0-9A-Fa-f]+(\\.[0-9A-Fa-f]+)?([eE]-?\\d*)?([pP][-+]\\d+)?",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(?<![A-Za-z0-9_])(\\d{1,2})[/\\-.](\\d{1,2})[/\\-.](\\d{4})(?![A-Za-z0-9_])",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(?<![a-zA-Z\\d])(?<![a-zA-Z\\d][.,])(\\d{4})-(\\d{2})-(\\d{2})(?!\\d|[.,]\\d)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(?<![A-Za-z])([+\\d]+(?:-[\\d]+)+)(?![A-Za-z])",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 273usize,
        id: "b34f534fbaf219b2",
        pattern: "\".*?(\"|$)|((?<=[\\t \",+])|^)[^\\t \",+]+",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wp-query.php",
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
            "regex parse error:\n    \".*?(\"|$)|((?<=[\\t \",+])|^)[^\\t \",+]+\n               ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 383usize,
        id: "b5f151ccd6df089f",
        pattern: "%=|\\+=|-=|\\*=|(?<!\\()/=",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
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
            "regex parse error:\n    %=|\\+=|-=|\\*=|(?<!\\()/=\n                  ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 411usize,
        id: "33faf2433e1632f6",
        pattern: "%\\{(?:[^\"\\}]|(?<!\\\\)\"(?:\\\\\"|[^\"])*(?<!\\\\)\")+\\}",
        engine: "Oniguruma",
        url: "https://github.com/vectordotdev/vrl/blob/eae43fef51bbe122a87281b5edfae5e03fe8d168/src/datadog/grok/parse_grok_rules.rs#L19",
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
            "regex parse error:\n    %\\{(?:[^\"\\}]|(?<!\\\\)\"(?:\\\\\"|[^\"])*(?<!\\\\)\")+\\}\n                 ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 570usize,
        id: "99e38a06e80875d2",
        pattern: "((?<!@)@)\\b(\\w+)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/asg017/sqlite-vec/blob/04d28bd21773981e2d266bbf6aa4efbd011eb4f6/site/sqlite.tmlanguage.json",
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
            "regex parse error:\n    ((?<!@)@)\\b(\\w+)\\b\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 572usize,
        id: "082c1adb1ade51db",
        pattern: "((?<!~)(?:~~)*)\\[([A-Za-z#*]\\w*),([^\\]]+)\\]",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/I18N/Extract.pm",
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
            "regex parse error:\n    ((?<!~)(?:~~)*)\\[([A-Za-z#*]\\w*),([^\\]]+)\\]\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 573usize,
        id: "bb7f74f9582de538",
        pattern: "((?<!~)(?:~~)*)\\[_([1-9]\\d*|\\*)\\]",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Locale/Maketext/Simple.pm",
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
            "regex parse error:\n    ((?<!~)(?:~~)*)\\[_([1-9]\\d*|\\*)\\]\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 574usize,
        id: "7775ac1f1d6eb9d8",
        pattern: "((?<!~)(?:~~)*)\\[_(\\d+)\\]",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/I18N/Extract.pm",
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
            "regex parse error:\n    ((?<!~)(?:~~)*)\\[_(\\d+)\\]\n     ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 607usize,
        id: "e4680cf59ae2c088",
        pattern: "((http|https)://[^\\s>]{1,300})(?<!\\?|!|\\.|,|:)",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/lib/gitlab/closing_issue_extractor.rb",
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
            "regex parse error:\n    ((http|https)://[^\\s>]{1,300})(?<!\\?|!|\\.|,|:)\n                                  ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 857usize,
        id: "46ff1c3032acefe2",
        pattern: "(?:(?<=-F|-I|-L|-isystem)|(?<![a-zA-Z0-9]))",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/keg_relocate.rb",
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
            "regex parse error:\n    (?:(?<=-F|-I|-L|-isystem)|(?<![a-zA-Z0-9]))\n       ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 1123usize,
        id: "d1a818364c8c4bac",
        pattern: "(?<!%)%(?:\\d+\\$?)?s",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/theme.php",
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
            "regex parse error:\n    (?<!%)%(?:\\d+\\$?)?s\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 1124usize,
        id: "87524a8e93cbb04e",
        pattern: "(?<!%)%([^%]+)%",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Bridge/Twig/Node/TransNode.php",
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
            "regex parse error:\n    (?<!%)%([^%]+)%\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 1126usize,
        id: "002be2336a40a897",
        pattern: "(?<!&)(?<!\\[)#(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/Rakefile",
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
            "regex parse error:\n    (?<!&)(?<!\\[)#(\\d+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 1127usize,
        id: "90d7c16e688f5494",
        pattern: "(?<!')'(.*?[^'])'(?!')",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseFormatConverter.php",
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
            "regex parse error:\n    (?<!')'(.*?[^'])'(?!')\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 1128usize,
        id: "7267c3123933cc97",
        pattern: "(?<!')'.*?[^']'(?!')",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/helpers/BaseFormatConverter.php",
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
            "regex parse error:\n    (?<!')'.*?[^']'(?!')\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 1131usize,
        id: "9eb8066cfc386240",
        pattern: "(?<!-)(src|background)=[\"'](.*)[\"']",
        engine: "PHP PCRE2",
        url: "https://github.com/PHPMailer/PHPMailer/blob/0dd0d099067f1ff8e0a3649cc989ca3f1975da64/src/PHPMailer.php",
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
            "regex parse error:\n    (?<!-)(src|background)=[\"'](.*)[\"']\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 1132usize,
        id: "8eddd82bf9b73f0c",
        pattern: "(?<!.)(i?(?:8|16|nt|64|128)|u?(?:16|32|64|128)|f?(?:32|64))(?=\\s*\\()",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
            "regex parse error:\n    (?<!.)(i?(?:8|16|nt|64|128)|u?(?:16|32|64|128)|f?(?:32|64))(?=\\s*\\()\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 1135usize,
        id: "baa0611bf3c3e4a0",
        pattern: "(?<!<br />)\\s*\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    (?<!<br />)\\s*\\n\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 1136usize,
        id: "371b1d93baee6947",
        pattern: "(?<!@)@php(.*?)@endphp",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/BladeCompiler.php",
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
            "regex parse error:\n    (?<!@)@php(.*?)@endphp\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 1137usize,
        id: "4fa1423426eb1a3d",
        pattern: "(?<!@)@verbatim(\\s*)(.*?)@endverbatim",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/BladeCompiler.php",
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
            "regex parse error:\n    (?<!@)@verbatim(\\s*)(.*?)@endverbatim\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 1141usize,
        id: "fe82edc8b1987f08",
        pattern: "(?<![\"'])\\b(True|False|Null)\\b(?![\"'])",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
            "regex parse error:\n    (?<![\"'])\\b(True|False|Null)\\b(?![\"'])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 1143usize,
        id: "7aa0c2491e247a0c",
        pattern: "(?<![:>.]\\s*)\\b([a-zA-Z_]\\w*)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some(
                "parse error at 13: a lookbehind in the Pcre dialect must have a bounded width (this one can match 1 or more characters); the DotNet, JavaScript dialects allow a wider lookbehind",
            ),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<![:>.]\\s*)\\b([a-zA-Z_]\\w*)\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 1142usize,
        id: "30bb8e0c325ec7fa",
        pattern: "(?<![:>.]\\s*)\\b([A-Z_][A-Z0-9_]*)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some(
                "parse error at 13: a lookbehind in the Pcre dialect must have a bounded width (this one can match 1 or more characters); the DotNet, JavaScript dialects allow a wider lookbehind",
            ),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<![:>.]\\s*)\\b([A-Z_][A-Z0-9_]*)\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 1144usize,
        id: "6ce0dd4c37f39312",
        pattern: "(?<![:>.]\\s*)\\b_\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
        dialect: "pcre",
        native: None,
        rust: None,
        native_compilation: support::Compilation {
            status: "not-compiled",
            error: Some(
                "parse error at 13: a lookbehind in the Pcre dialect must have a bounded width (this one can match 1 or more characters); the DotNet, JavaScript dialects allow a wider lookbehind",
            ),
        },
        rust_compilation: support::Compilation {
            status: "not-applicable",
            error: None,
        },
        reference_error: Some(
            "regex parse error:\n    (?<![:>.]\\s*)\\b_\\b\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 1153usize,
        id: "8b77ec2647472e35",
        pattern: "(?<![\\w.|])([a-zA-Z_]\\w*)\\s*\\(",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Security.php",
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
            "regex parse error:\n    (?<![\\w.|])([a-zA-Z_]\\w*)\\s*\\(\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 1155usize,
        id: "0bef468c361b915d",
        pattern: "(?<![\\w@./])(www\\.[\\w-]+(?:\\.[\\w-]+)+(?:[/?#][^\\s<]*)?|[\\w.+-]+@[\\w-]+(?:\\.[\\w-]+)+)",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Markdown/ParsedownGravTrait.php",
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
            "regex parse error:\n    (?<![\\w@./])(www\\.[\\w-]+(?:\\.[\\w-]+)+(?:[/?#][^\\s<]*)?|[\\w.+-]+@[\\w-]+(?:\\.[\\w-]+)+)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 1158usize,
        id: "33136d851fc70cf1",
        pattern: "(?<![\\w\\d.])\\d+(?![pPeE.0-9])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
            "regex parse error:\n    (?<![\\w\\d.])\\d+(?![pPeE.0-9])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 1159usize,
        id: "086f9b260f77d817",
        pattern: "(?<![\\w\\d.])\\d+(\\.\\d+)?([eE]-?\\d*)?",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
            "regex parse error:\n    (?<![\\w\\d.])\\d+(\\.\\d+)?([eE]-?\\d*)?\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 1156usize,
        id: "f4f6d7f4577f2c99",
        pattern: "(?<![\\w\\d.])0[xX][0-9A-Fa-f]+(?![pPeE.0-9])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
            "regex parse error:\n    (?<![\\w\\d.])0[xX][0-9A-Fa-f]+(?![pPeE.0-9])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 1157usize,
        id: "ccf4cb0382e1a59a",
        pattern: "(?<![\\w\\d.])0[xX][0-9A-Fa-f]+(\\.[0-9A-Fa-f]+)?([eE]-?\\d*)?([pP][-+]\\d+)?",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/darkoperator/vscode-language-aggressor/blob/43714d511744a910fac15e8927ded847ba800a90/syntaxes/cna.tmLanguage.json",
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
            "regex parse error:\n    (?<![\\w\\d.])0[xX][0-9A-Fa-f]+(\\.[0-9A-Fa-f]+)?([eE]-?\\d*)?([pP][-+]\\d+)?\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 14826usize,
        id: "989b2a46be9cdbd2",
        pattern: "(?<![A-Za-z0-9_])(\\d{1,2})[/\\-.](\\d{1,2})[/\\-.](\\d{4})(?![A-Za-z0-9_])",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L474",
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
            "regex parse error:\n    (?<![A-Za-z0-9_])(\\d{1,2})[/\\-.](\\d{1,2})[/\\-.](\\d{4})(?![A-Za-z0-9_])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 14326usize,
        id: "2739eac263c70f03",
        pattern: "(?<![a-zA-Z\\d])(?<![a-zA-Z\\d][.,])(\\d{4})-(\\d{2})-(\\d{2})(?!\\d|[.,]\\d)",
        engine: "Rust fancy-regex",
        url: "https://github.com/pnnbao97/sea-g2p/blob/ee2e80b0ac47f1d9403f5c5fd88ecd6265e4e6b1/src/lang/vi/datestime.rs#L46",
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
            "regex parse error:\n    (?<![a-zA-Z\\d])(?<![a-zA-Z\\d][.,])(\\d{4})-(\\d{2})-(\\d{2})(?!\\d|[.,]\\d)\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 14786usize,
        id: "2e3a806d061b104f",
        pattern: "(?<![A-Za-z])([+\\d]+(?:-[\\d]+)+)(?![A-Za-z])",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/normalize.rs#L103",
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
            "regex parse error:\n    (?<![A-Za-z])([+\\d]+(?:-[\\d]+)+)(?![A-Za-z])\n    ^^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_b34f534fbaf219b2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B34F534FBAF219B2, GROUP_NAME, "count_pcre_t_t_b34f534fbaf219b2")]
    #[bench::empty(args = (0usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::space_run(args = (8usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::alternating(args = (10usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b34f534fbaf219b2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b34f534fbaf219b2)]
    fn native_b34f534fbaf219b2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b34f534fbaf219b2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b5f151ccd6df089f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B5F151CCD6DF089F,
        GROUP_NAME,
        "count_pcre_pattern_b5f151ccd6df089f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::space_run(args = (8usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::alternating(args = (10usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b5f151ccd6df089f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b5f151ccd6df089f)]
    fn native_b5f151ccd6df089f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b5f151ccd6df089f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33faf2433e1632f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33FAF2433E1632F6,
        GROUP_NAME,
        "count_pcre_pattern_33faf2433e1632f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33faf2433e1632f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33faf2433e1632f6)]
    fn native_33faf2433e1632f6(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33faf2433e1632f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99e38a06e80875d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99E38A06E80875D2,
        GROUP_NAME,
        "count_pcre_b_w_b_99e38a06e80875d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::space_run(args = (8usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::alternating(args = (10usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99e38a06e80875d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99e38a06e80875d2)]
    fn native_99e38a06e80875d2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99e38a06e80875d2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_082c1adb1ade51db(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_082C1ADB1ADE51DB,
        GROUP_NAME,
        "count_pcre_a_za_z_w_082c1adb1ade51db"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::zero_run(args = (7usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::space_run(args = (8usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::newline_run(args = (9usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::alternating(args = (10usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_082c1adb1ade51db)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_082c1adb1ade51db)]
    fn native_082c1adb1ade51db(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_082c1adb1ade51db"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb7f74f9582de538(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB7F74F9582DE538,
        GROUP_NAME,
        "count_pcre_1_9_d_bb7f74f9582de538"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb7f74f9582de538)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb7f74f9582de538)]
    fn native_bb7f74f9582de538(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb7f74f9582de538"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7775ac1f1d6eb9d8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7775AC1F1D6EB9D8, GROUP_NAME, "count_pcre_d_7775ac1f1d6eb9d8")]
    #[bench::empty(args = (0usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::space_run(args = (8usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::alternating(args = (10usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7775ac1f1d6eb9d8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7775ac1f1d6eb9d8)]
    fn native_7775ac1f1d6eb9d8(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7775ac1f1d6eb9d8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e4680cf59ae2c088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E4680CF59AE2C088,
        GROUP_NAME,
        "count_pcre_http_https_s_1_e4680cf59ae2c088"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::space_run(args = (8usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::alternating(args = (10usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e4680cf59ae2c088)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e4680cf59ae2c088)]
    fn native_e4680cf59ae2c088(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e4680cf59ae2c088"
        );
        std::hint::black_box(result)
    }
    fn setup_native_46ff1c3032acefe2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_46FF1C3032ACEFE2,
        GROUP_NAME,
        "count_pcre_f_i_l_isystem_46ff1c3032acefe2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::space_run(args = (8usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::alternating(args = (10usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_46ff1c3032acefe2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_46ff1c3032acefe2)]
    fn native_46ff1c3032acefe2(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_46ff1c3032acefe2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1a818364c8c4bac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D1A818364C8C4BAC, GROUP_NAME, "count_pcre_d_s_d1a818364c8c4bac")]
    #[bench::empty(args = (0usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1a818364c8c4bac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1a818364c8c4bac)]
    fn native_d1a818364c8c4bac(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1a818364c8c4bac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_87524a8e93cbb04e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_87524A8E93CBB04E,
        GROUP_NAME,
        "count_pcre_pattern_87524a8e93cbb04e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::space_run(args = (8usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::alternating(args = (10usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_87524a8e93cbb04e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_87524a8e93cbb04e)]
    fn native_87524a8e93cbb04e(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_87524a8e93cbb04e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_002be2336a40a897(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_002BE2336A40A897, GROUP_NAME, "count_pcre_d_002be2336a40a897")]
    #[bench::empty(args = (0usize), setup = setup_native_002be2336a40a897)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_002be2336a40a897)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_002be2336a40a897)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_002be2336a40a897)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_002be2336a40a897)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_002be2336a40a897)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_002be2336a40a897)]
    #[bench::zero_run(args = (7usize), setup = setup_native_002be2336a40a897)]
    #[bench::space_run(args = (8usize), setup = setup_native_002be2336a40a897)]
    #[bench::newline_run(args = (9usize), setup = setup_native_002be2336a40a897)]
    #[bench::alternating(args = (10usize), setup = setup_native_002be2336a40a897)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_002be2336a40a897)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_002be2336a40a897)]
    fn native_002be2336a40a897(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_002be2336a40a897"
        );
        std::hint::black_box(result)
    }
    fn setup_native_90d7c16e688f5494(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_90D7C16E688F5494,
        GROUP_NAME,
        "count_pcre_pattern_90d7c16e688f5494"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::zero_run(args = (7usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::space_run(args = (8usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::newline_run(args = (9usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::alternating(args = (10usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_90d7c16e688f5494)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_90d7c16e688f5494)]
    fn native_90d7c16e688f5494(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_90d7c16e688f5494"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7267c3123933cc97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7267C3123933CC97,
        GROUP_NAME,
        "count_pcre_pattern_7267c3123933cc97"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7267c3123933cc97)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7267c3123933cc97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7267c3123933cc97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7267c3123933cc97)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7267c3123933cc97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7267c3123933cc97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7267c3123933cc97)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7267c3123933cc97)]
    #[bench::space_run(args = (8usize), setup = setup_native_7267c3123933cc97)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7267c3123933cc97)]
    #[bench::alternating(args = (10usize), setup = setup_native_7267c3123933cc97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7267c3123933cc97)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7267c3123933cc97)]
    fn native_7267c3123933cc97(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7267c3123933cc97"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9eb8066cfc386240(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9EB8066CFC386240,
        GROUP_NAME,
        "count_pcre_src_background_9eb8066cfc386240"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::space_run(args = (8usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::alternating(args = (10usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9eb8066cfc386240)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9eb8066cfc386240)]
    fn native_9eb8066cfc386240(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9eb8066cfc386240"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8eddd82bf9b73f0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8EDDD82BF9B73F0C,
        GROUP_NAME,
        "count_pcre_i_8_16_nt_8eddd82bf9b73f0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8eddd82bf9b73f0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8eddd82bf9b73f0c)]
    fn native_8eddd82bf9b73f0c(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8eddd82bf9b73f0c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_baa0611bf3c3e4a0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BAA0611BF3C3E4A0,
        GROUP_NAME,
        "count_pcre_br_s_n_baa0611bf3c3e4a0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::space_run(args = (8usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::alternating(args = (10usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_baa0611bf3c3e4a0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_baa0611bf3c3e4a0)]
    fn native_baa0611bf3c3e4a0(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_baa0611bf3c3e4a0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_371b1d93baee6947(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_371B1D93BAEE6947,
        GROUP_NAME,
        "count_pcre_php_endphp_371b1d93baee6947"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_371b1d93baee6947)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_371b1d93baee6947)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_371b1d93baee6947)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_371b1d93baee6947)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_371b1d93baee6947)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_371b1d93baee6947)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_371b1d93baee6947)]
    #[bench::zero_run(args = (7usize), setup = setup_native_371b1d93baee6947)]
    #[bench::space_run(args = (8usize), setup = setup_native_371b1d93baee6947)]
    #[bench::newline_run(args = (9usize), setup = setup_native_371b1d93baee6947)]
    #[bench::alternating(args = (10usize), setup = setup_native_371b1d93baee6947)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_371b1d93baee6947)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_371b1d93baee6947)]
    fn native_371b1d93baee6947(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_371b1d93baee6947"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4fa1423426eb1a3d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4FA1423426EB1A3D,
        GROUP_NAME,
        "count_pcre_verbatim_s_endverbatim_4fa1423426eb1a3d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::space_run(args = (8usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::alternating(args = (10usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4fa1423426eb1a3d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4fa1423426eb1a3d)]
    fn native_4fa1423426eb1a3d(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4fa1423426eb1a3d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fe82edc8b1987f08(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FE82EDC8B1987F08,
        GROUP_NAME,
        "count_pcre_b_true_false_null_fe82edc8b1987f08"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::space_run(args = (8usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::alternating(args = (10usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fe82edc8b1987f08)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fe82edc8b1987f08)]
    fn native_fe82edc8b1987f08(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fe82edc8b1987f08"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8b77ec2647472e35(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8B77EC2647472E35,
        GROUP_NAME,
        "count_pcre_w_a_za_z_8b77ec2647472e35"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::space_run(args = (8usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::alternating(args = (10usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8b77ec2647472e35)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8b77ec2647472e35)]
    fn native_8b77ec2647472e35(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8b77ec2647472e35"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0bef468c361b915d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0BEF468C361B915D,
        GROUP_NAME,
        "count_pcre_w_www_w_w_0bef468c361b915d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0bef468c361b915d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0bef468c361b915d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0bef468c361b915d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0bef468c361b915d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0bef468c361b915d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0bef468c361b915d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0bef468c361b915d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0bef468c361b915d)]
    #[bench::space_run(args = (8usize), setup = setup_native_0bef468c361b915d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0bef468c361b915d)]
    #[bench::alternating(args = (10usize), setup = setup_native_0bef468c361b915d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0bef468c361b915d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0bef468c361b915d)]
    fn native_0bef468c361b915d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0bef468c361b915d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33136d851fc70cf1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33136D851FC70CF1,
        GROUP_NAME,
        "count_pcre_w_d_d_ppee_33136d851fc70cf1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::space_run(args = (8usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::alternating(args = (10usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33136d851fc70cf1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33136d851fc70cf1)]
    fn native_33136d851fc70cf1(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33136d851fc70cf1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_086f9b260f77d817(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_086F9B260F77D817,
        GROUP_NAME,
        "count_pcre_w_d_d_d_086f9b260f77d817"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_086f9b260f77d817)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_086f9b260f77d817)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_086f9b260f77d817)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_086f9b260f77d817)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_086f9b260f77d817)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_086f9b260f77d817)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_086f9b260f77d817)]
    #[bench::zero_run(args = (7usize), setup = setup_native_086f9b260f77d817)]
    #[bench::space_run(args = (8usize), setup = setup_native_086f9b260f77d817)]
    #[bench::newline_run(args = (9usize), setup = setup_native_086f9b260f77d817)]
    #[bench::alternating(args = (10usize), setup = setup_native_086f9b260f77d817)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_086f9b260f77d817)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_086f9b260f77d817)]
    fn native_086f9b260f77d817(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_086f9b260f77d817"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f4f6d7f4577f2c99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F4F6D7F4577F2C99,
        GROUP_NAME,
        "count_pcre_w_d_0_xx_f4f6d7f4577f2c99"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::space_run(args = (8usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::alternating(args = (10usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f4f6d7f4577f2c99)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f4f6d7f4577f2c99)]
    fn native_f4f6d7f4577f2c99(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f4f6d7f4577f2c99"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ccf4cb0382e1a59a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CCF4CB0382E1A59A,
        GROUP_NAME,
        "count_pcre_w_d_0_xx_ccf4cb0382e1a59a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::space_run(args = (8usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::alternating(args = (10usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ccf4cb0382e1a59a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ccf4cb0382e1a59a)]
    fn native_ccf4cb0382e1a59a(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ccf4cb0382e1a59a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_989b2a46be9cdbd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_989B2A46BE9CDBD2,
        GROUP_NAME,
        "count_pcre_a_za_z0_9_989b2a46be9cdbd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::space_run(args = (8usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::alternating(args = (10usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_989b2a46be9cdbd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_989b2a46be9cdbd2)]
    fn native_989b2a46be9cdbd2(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_989b2a46be9cdbd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2739eac263c70f03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2739EAC263C70F03,
        GROUP_NAME,
        "count_pcre_a_za_z_d_2739eac263c70f03"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2739eac263c70f03)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2739eac263c70f03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2739eac263c70f03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2739eac263c70f03)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2739eac263c70f03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2739eac263c70f03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2739eac263c70f03)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2739eac263c70f03)]
    #[bench::space_run(args = (8usize), setup = setup_native_2739eac263c70f03)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2739eac263c70f03)]
    #[bench::alternating(args = (10usize), setup = setup_native_2739eac263c70f03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2739eac263c70f03)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2739eac263c70f03)]
    fn native_2739eac263c70f03(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2739eac263c70f03"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e3a806d061b104f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E3A806D061B104F,
        GROUP_NAME,
        "count_pcre_a_za_z_d_2e3a806d061b104f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e3a806d061b104f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e3a806d061b104f)]
    fn native_2e3a806d061b104f(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e3a806d061b104f"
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
                criterion::BenchmarkId::new(NATIVE_B34F534FBAF219B2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b34f534fbaf219b2(regime);
                    bencher.iter(|| native_b34f534fbaf219b2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B5F151CCD6DF089F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b5f151ccd6df089f(regime);
                    bencher.iter(|| native_b5f151ccd6df089f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33FAF2433E1632F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33faf2433e1632f6(regime);
                    bencher.iter(|| native_33faf2433e1632f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99E38A06E80875D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99e38a06e80875d2(regime);
                    bencher.iter(|| native_99e38a06e80875d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_082C1ADB1ADE51DB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_082c1adb1ade51db(regime);
                    bencher.iter(|| native_082c1adb1ade51db(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB7F74F9582DE538.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb7f74f9582de538(regime);
                    bencher.iter(|| native_bb7f74f9582de538(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7775AC1F1D6EB9D8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7775ac1f1d6eb9d8(regime);
                    bencher.iter(|| native_7775ac1f1d6eb9d8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E4680CF59AE2C088.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e4680cf59ae2c088(regime);
                    bencher.iter(|| native_e4680cf59ae2c088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_46FF1C3032ACEFE2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_46ff1c3032acefe2(regime);
                    bencher.iter(|| native_46ff1c3032acefe2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1A818364C8C4BAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1a818364c8c4bac(regime);
                    bencher.iter(|| native_d1a818364c8c4bac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_87524A8E93CBB04E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_87524a8e93cbb04e(regime);
                    bencher.iter(|| native_87524a8e93cbb04e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_002BE2336A40A897.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_002be2336a40a897(regime);
                    bencher.iter(|| native_002be2336a40a897(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_90D7C16E688F5494.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_90d7c16e688f5494(regime);
                    bencher.iter(|| native_90d7c16e688f5494(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7267C3123933CC97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7267c3123933cc97(regime);
                    bencher.iter(|| native_7267c3123933cc97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9EB8066CFC386240.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9eb8066cfc386240(regime);
                    bencher.iter(|| native_9eb8066cfc386240(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8EDDD82BF9B73F0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8eddd82bf9b73f0c(regime);
                    bencher.iter(|| native_8eddd82bf9b73f0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BAA0611BF3C3E4A0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_baa0611bf3c3e4a0(regime);
                    bencher.iter(|| native_baa0611bf3c3e4a0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_371B1D93BAEE6947.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_371b1d93baee6947(regime);
                    bencher.iter(|| native_371b1d93baee6947(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4FA1423426EB1A3D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4fa1423426eb1a3d(regime);
                    bencher.iter(|| native_4fa1423426eb1a3d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FE82EDC8B1987F08.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fe82edc8b1987f08(regime);
                    bencher.iter(|| native_fe82edc8b1987f08(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8B77EC2647472E35.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8b77ec2647472e35(regime);
                    bencher.iter(|| native_8b77ec2647472e35(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0BEF468C361B915D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0bef468c361b915d(regime);
                    bencher.iter(|| native_0bef468c361b915d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33136D851FC70CF1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33136d851fc70cf1(regime);
                    bencher.iter(|| native_33136d851fc70cf1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_086F9B260F77D817.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_086f9b260f77d817(regime);
                    bencher.iter(|| native_086f9b260f77d817(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F4F6D7F4577F2C99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f4f6d7f4577f2c99(regime);
                    bencher.iter(|| native_f4f6d7f4577f2c99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CCF4CB0382E1A59A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ccf4cb0382e1a59a(regime);
                    bencher.iter(|| native_ccf4cb0382e1a59a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_989B2A46BE9CDBD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_989b2a46be9cdbd2(regime);
                    bencher.iter(|| native_989b2a46be9cdbd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2739EAC263C70F03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2739eac263c70f03(regime);
                    bencher.iter(|| native_2739eac263c70f03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E3A806D061B104F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e3a806d061b104f(regime);
                    bencher.iter(|| native_2e3a806d061b104f(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_B34F534FBAF219B2 , NATIVE_B5F151CCD6DF089F , NATIVE_33FAF2433E1632F6 , NATIVE_99E38A06E80875D2 , NATIVE_082C1ADB1ADE51DB , NATIVE_BB7F74F9582DE538 , NATIVE_7775AC1F1D6EB9D8 , NATIVE_E4680CF59AE2C088 , NATIVE_46FF1C3032ACEFE2 , NATIVE_D1A818364C8C4BAC , NATIVE_87524A8E93CBB04E , NATIVE_002BE2336A40A897 , NATIVE_90D7C16E688F5494 , NATIVE_7267C3123933CC97 , NATIVE_9EB8066CFC386240 , NATIVE_8EDDD82BF9B73F0C , NATIVE_BAA0611BF3C3E4A0 , NATIVE_371B1D93BAEE6947 , NATIVE_4FA1423426EB1A3D , NATIVE_FE82EDC8B1987F08 , NATIVE_8B77EC2647472E35 , NATIVE_0BEF468C361B915D , NATIVE_33136D851FC70CF1 , NATIVE_086F9B260F77D817 , NATIVE_F4F6D7F4577F2C99 , NATIVE_CCF4CB0382E1A59A , NATIVE_989B2A46BE9CDBD2 , NATIVE_2739EAC263C70F03 , NATIVE_2E3A806D061B104F] , } , } ,);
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
