//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookahead_000";
regexity::regex!(Native0, " ( (?! \\n) \\s )+ \\n ", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    " ( [^\\S\\n]+ | [0-9_A-Za-z\\x80-\\xff]+ | . ) (?: (?!< \\n) [^\\S\\n])? ",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Native2, " (?!(\\$|\\.\\.\\.|&))", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, " [\\$\\@] (?! [{] [}] ) \\S+ ", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Native4, " \\A ( [\\$\\@] ) [{] (?! \\^ ) ", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Native5, " \\A - (?! all \\b ) ", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Native6, " ^ = (?! cut ) ", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Native7, " ^ = (?! head\\d\\s+VERSION\\b ) ", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Native8, "%(?![A-Fa-f0-9]{2})", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Native9,
    "&(?!#(?:\\d+|x[a-f0-9]+);|[a-z1-4]{1,8};)",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "&(?![A-Za-z]{0,4}\\w{2,3};|#[0-9]{2,3};)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "&([^#])(?![a-z1-4]{1,8};)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "&[a-z]{2,}(?![a-z;])", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "(&#(?:x0*[0-9a-f]{2,5}(?![0-9a-f;])|(?:0*\\d{2,4}(?![0-9;]))))",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "(&#0*58(?![;0-9])|&#x0*3a(?![;a-f0-9]))",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "((([egimosxradlupcn]*)))(?=(\\s+\\S|\\s*[;\\,\\#\\{\\}\\)]|\\s*$))",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "((?:(?![$.]|&(?=\\$)).)*)(?:((?:\\.\\.\\.)?(?:\\$|&)[^\\s]+)(?:(\\s+)(.*))?)?",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Native17,
    "((?:(?:\\+|-|\\*)\\%?|/|%|<<|>>|&|\\|(?=[^\\|])|\\^)?=)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "((?:\\+|-|\\*)\\%?|/(?!/)|%)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Native19,
    "((?:href|src) *= *['\"](?!(http|ftp)))",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Native20,
    "((?=.*\\d)(?=.*[a-z])(?=.*[A-Z])(?=.*[\\W]).{6,20})",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "(.)(?=[A-Z])", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Native22,
    "(/\\*)(?:\\s*((@)internal)(?=\\s|(\\*/)))?",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "(<(?!\\!)[\\/]*)([^\\s>]+)([^>]*)",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "(<(?!img)[^<>]+/?>)?(\\s*)(<img [^>\\n]+>)",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Native25, "(<)(?=template.*[^/>]*/>\\s*$)", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "(<)(template)(?![^/>]*/>\\s*$)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Native27,
    "(<)(template)(?=[^>]*>[^/>]*</template>)",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Native28, "(<)(style)\\b(?=[^/>]*/>\\s*$)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Native29,
    "(<)(template)\\b(?=[^>]*lang=('haml'|\"haml\"))(?![^/>]*/>\\s*$)",
    dialect = Pcre
);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(
    Native30,
    "(<)(template)\\b(?=[^>]*lang=('slim'|\"slim\"))(?![^/>]*/>\\s*$)",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Native31,
    "(<)(template)\\b(?=[^>]*lang=('slm'|\"slm\"))(?![^/>]*/>\\s*$)",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 92usize,
        id: "34027a6beefcff25",
        pattern: " ( (?! \\n) \\s )+ \\n ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/CodeLayout/ProhibitTrailingWhitespace.pm",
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
            "regex parse error:\n     ( (?! \\n) \\s )+ \\n \n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 96usize,
        id: "d0152245b7aa02f6",
        pattern: " ( [^\\S\\n]+ | [0-9_A-Za-z\\x80-\\xff]+ | . ) (?: (?!< \\n) [^\\S\\n])? ",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/lib/Drupal/Component/Diff/WordLevelDiff.php",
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
            "regex parse error:\n     ( [^\\S\\n]+ | [0-9_A-Za-z\\x80-\\xff]+ | . ) (?: (?!< \\n) [^\\S\\n])? \n                                                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 102usize,
        id: "541a1a6022d25f6b",
        pattern: " (?!(\\$|\\.\\.\\.|&))",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/PhpVisitor/Reflector/ClassLikeDocblockParser.php",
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
            "regex parse error:\n     (?!(\\$|\\.\\.\\.|&))\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 161usize,
        id: "8a4b79d2e5ee18c4",
        pattern: " [\\$\\@] (?! [{] [}] ) \\S+ ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/RequireInterpolationOfMetachars.pm",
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
            "regex parse error:\n     [\\$\\@] (?! [{] [}] ) \\S+ \n            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 177usize,
        id: "f9d2e3f11b5ff7e5",
        pattern: " \\A ( [\\$\\@] ) [{] (?! \\^ ) ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
            "regex parse error:\n     \\A ( [\\$\\@] ) [{] (?! \\^ ) \n                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 180usize,
        id: "789adaf0991bbf47",
        pattern: " \\A - (?! all \\b ) ",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Sub/Exporter/Progressive.pm",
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
            "regex parse error:\n     \\A - (?! all \\b ) \n          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 213usize,
        id: "37b4d797c0f1e2d1",
        pattern: " ^ = (?! cut ) ",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Module/BumpVersion.pm",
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
            "regex parse error:\n     ^ = (?! cut ) \n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 214usize,
        id: "a118666c8cfb344b",
        pattern: " ^ = (?! head\\d\\s+VERSION\\b ) ",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Module/BumpVersion.pm",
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
            "regex parse error:\n     ^ = (?! head\\d\\s+VERSION\\b ) \n         ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 350usize,
        id: "2782087ce663ce8b",
        pattern: "%(?![A-Fa-f0-9]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/Requests/src/Iri.php",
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
            "regex parse error:\n    %(?![A-Fa-f0-9]{2})\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 427usize,
        id: "7a33dbc140e1c56c",
        pattern: "&(?!#(?:\\d+|x[a-f0-9]+);|[a-z1-4]{1,8};)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    &(?!#(?:\\d+|x[a-f0-9]+);|[a-z1-4]{1,8};)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 429usize,
        id: "a081d41bfb3c89e0",
        pattern: "&(?![A-Za-z]{0,4}\\w{2,3};|#[0-9]{2,3};)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    &(?![A-Za-z]{0,4}\\w{2,3};|#[0-9]{2,3};)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 436usize,
        id: "1f59d5007b1b7154",
        pattern: "&([^#])(?![a-z1-4]{1,8};)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
            "regex parse error:\n    &([^#])(?![a-z1-4]{1,8};)\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 447usize,
        id: "bda839c16e79eca1",
        pattern: "&[a-z]{2,}(?![a-z;])",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
            "regex parse error:\n    &[a-z]{2,}(?![a-z;])\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 526usize,
        id: "2f9f74756f66ddac",
        pattern: "(&#(?:x0*[0-9a-f]{2,5}(?![0-9a-f;])|(?:0*\\d{2,4}(?![0-9;]))))",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/core/Security.php",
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
            "regex parse error:\n    (&#(?:x0*[0-9a-f]{2,5}(?![0-9a-f;])|(?:0*\\d{2,4}(?![0-9;]))))\n                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 527usize,
        id: "33343cf448fd4f57",
        pattern: "(&#0*58(?![;0-9])|&#x0*3a(?![;a-f0-9]))",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
            "regex parse error:\n    (&#0*58(?![;0-9])|&#x0*3a(?![;a-f0-9]))\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 536usize,
        id: "c905477333291f09",
        pattern: "((([egimosxradlupcn]*)))(?=(\\s+\\S|\\s*[;\\,\\#\\{\\}\\)]|\\s*$))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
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
            "regex parse error:\n    ((([egimosxradlupcn]*)))(?=(\\s+\\S|\\s*[;\\,\\#\\{\\}\\)]|\\s*$))\n                            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 545usize,
        id: "9f699feb68ac912c",
        pattern: "((?:(?![$.]|&(?=\\$)).)*)(?:((?:\\.\\.\\.)?(?:\\$|&)[^\\s]+)(?:(\\s+)(.*))?)?",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Standards/PEAR/Sniffs/Commenting/FunctionCommentSniff.php",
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
            "regex parse error:\n    ((?:(?![$.]|&(?=\\$)).)*)(?:((?:\\.\\.\\.)?(?:\\$|&)[^\\s]+)(?:(\\s+)(.*))?)?\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 546usize,
        id: "84ec91a12b7c52e3",
        pattern: "((?:(?:\\+|-|\\*)\\%?|/|%|<<|>>|&|\\|(?=[^\\|])|\\^)?=)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
            "regex parse error:\n    ((?:(?:\\+|-|\\*)\\%?|/|%|<<|>>|&|\\|(?=[^\\|])|\\^)?=)\n                                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 557usize,
        id: "fbb154c5fd974d5e",
        pattern: "((?:\\+|-|\\*)\\%?|/(?!/)|%)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
            "regex parse error:\n    ((?:\\+|-|\\*)\\%?|/(?!/)|%)\n                     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 569usize,
        id: "c7c4cbc7fba90d41",
        pattern: "((?:href|src) *= *['\"](?!(http|ftp)))",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Twig/Extension/GravExtension.php",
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
            "regex parse error:\n    ((?:href|src) *= *['\"](?!(http|ftp)))\n                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 14369usize,
        id: "1122a991ae7d72cd",
        pattern: "((?=.*\\d)(?=.*[a-z])(?=.*[A-Z])(?=.*[\\W]).{6,20})",
        engine: "Rust fancy-regex",
        url: "https://github.com/ai-super-dev/AppFlowy/blob/eb2eaccdc3436755349974f77087f584e366d305/frontend/rust-lib/flowy-user/src/entities/parser/user_password.rs#L54",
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
            "regex parse error:\n    ((?=.*\\d)(?=.*[a-z])(?=.*[A-Z])(?=.*[\\W]).{6,20})\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 627usize,
        id: "dbef403ef5e88d83",
        pattern: "(.)(?=[A-Z])",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Support/Str.php",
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
            "regex parse error:\n    (.)(?=[A-Z])\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 737usize,
        id: "66e08cd7a275dfae",
        pattern: "(/\\*)(?:\\s*((@)internal)(?=\\s|(\\*/)))?",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/AnimalLogic/AL_usd_vscode_extension/blob/69b7e01df6446487c2d0c6124ba48aa7b38be686/syntaxes/usd.tmLanguage.json",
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
            "regex parse error:\n    (/\\*)(?:\\s*((@)internal)(?=\\s|(\\*/)))?\n                            ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 767usize,
        id: "f75d649267490507",
        pattern: "(<(?!\\!)[\\/]*)([^\\s>]+)([^>]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
            "regex parse error:\n    (<(?!\\!)[\\/]*)([^\\s>]+)([^>]*)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 768usize,
        id: "a105f63e5b56c5e3",
        pattern: "(<(?!img)[^<>]+/?>)?(\\s*)(<img [^>\\n]+>)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/services/inline_uploads.rb",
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
            "regex parse error:\n    (<(?!img)[^<>]+/?>)?(\\s*)(<img [^>\\n]+>)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 771usize,
        id: "8d685a04e5e6905e",
        pattern: "(<)(?=template.*[^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
            "regex parse error:\n    (<)(?=template.*[^/>]*/>\\s*$)\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 773usize,
        id: "d4c3366eaeed6ff5",
        pattern: "(<)(template)(?![^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
            "regex parse error:\n    (<)(template)(?![^/>]*/>\\s*$)\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 774usize,
        id: "a2a69a4132abf772",
        pattern: "(<)(template)(?=[^>]*>[^/>]*</template>)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
            "regex parse error:\n    (<)(template)(?=[^>]*>[^/>]*</template>)\n                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 772usize,
        id: "9e9320b4b1d7c822",
        pattern: "(<)(style)\\b(?=[^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
            "regex parse error:\n    (<)(style)\\b(?=[^/>]*/>\\s*$)\n                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 775usize,
        id: "8f87c5a69d362864",
        pattern: "(<)(template)\\b(?=[^>]*lang=('haml'|\"haml\"))(?![^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
            "regex parse error:\n    (<)(template)\\b(?=[^>]*lang=('haml'|\"haml\"))(?![^/>]*/>\\s*$)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 778usize,
        id: "9d95c312721b9436",
        pattern: "(<)(template)\\b(?=[^>]*lang=('slim'|\"slim\"))(?![^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
            "regex parse error:\n    (<)(template)\\b(?=[^>]*lang=('slim'|\"slim\"))(?![^/>]*/>\\s*$)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 779usize,
        id: "dc5ad90d933290ce",
        pattern: "(<)(template)\\b(?=[^>]*lang=('slm'|\"slm\"))(?![^/>]*/>\\s*$)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vuejs/vetur/blob/96aaa707f8ca629f0883c57a47adb0e58995936d/syntaxes/vue.tmLanguage.json",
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
            "regex parse error:\n    (<)(template)\\b(?=[^>]*lang=('slm'|\"slm\"))(?![^/>]*/>\\s*$)\n                   ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_34027a6beefcff25(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_34027A6BEEFCFF25,
        GROUP_NAME,
        "count_pcre_n_s_n_34027a6beefcff25"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_34027a6beefcff25)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_34027a6beefcff25)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_34027a6beefcff25)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_34027a6beefcff25)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_34027a6beefcff25)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_34027a6beefcff25)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_34027a6beefcff25)]
    #[bench::zero_run(args = (7usize), setup = setup_native_34027a6beefcff25)]
    #[bench::space_run(args = (8usize), setup = setup_native_34027a6beefcff25)]
    #[bench::newline_run(args = (9usize), setup = setup_native_34027a6beefcff25)]
    #[bench::alternating(args = (10usize), setup = setup_native_34027a6beefcff25)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_34027a6beefcff25)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_34027a6beefcff25)]
    fn native_34027a6beefcff25(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_34027a6beefcff25"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d0152245b7aa02f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D0152245B7AA02F6,
        GROUP_NAME,
        "count_pcre_s_n_0_9_d0152245b7aa02f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d0152245b7aa02f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d0152245b7aa02f6)]
    fn native_d0152245b7aa02f6(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d0152245b7aa02f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_541a1a6022d25f6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_541A1A6022D25F6B,
        GROUP_NAME,
        "count_pcre_pattern_541a1a6022d25f6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::space_run(args = (8usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::alternating(args = (10usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_541a1a6022d25f6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_541a1a6022d25f6b)]
    fn native_541a1a6022d25f6b(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_541a1a6022d25f6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8a4b79d2e5ee18c4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_8A4B79D2E5EE18C4, GROUP_NAME, "count_pcre_s_8a4b79d2e5ee18c4")]
    #[bench::empty(args = (0usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8a4b79d2e5ee18c4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8a4b79d2e5ee18c4)]
    fn native_8a4b79d2e5ee18c4(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8a4b79d2e5ee18c4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f9d2e3f11b5ff7e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F9D2E3F11B5FF7E5, GROUP_NAME, "count_pcre_a_f9d2e3f11b5ff7e5")]
    #[bench::empty(args = (0usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::space_run(args = (8usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::alternating(args = (10usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f9d2e3f11b5ff7e5)]
    fn native_f9d2e3f11b5ff7e5(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f9d2e3f11b5ff7e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_789adaf0991bbf47(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_789ADAF0991BBF47,
        GROUP_NAME,
        "count_pcre_a_all_b_789adaf0991bbf47"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::zero_run(args = (7usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::space_run(args = (8usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::newline_run(args = (9usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::alternating(args = (10usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_789adaf0991bbf47)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_789adaf0991bbf47)]
    fn native_789adaf0991bbf47(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_789adaf0991bbf47"
        );
        std::hint::black_box(result)
    }
    fn setup_native_37b4d797c0f1e2d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_37B4D797C0F1E2D1, GROUP_NAME, "count_pcre_cut_37b4d797c0f1e2d1")]
    #[bench::empty(args = (0usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_37b4d797c0f1e2d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_37b4d797c0f1e2d1)]
    fn native_37b4d797c0f1e2d1(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_37b4d797c0f1e2d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a118666c8cfb344b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A118666C8CFB344B,
        GROUP_NAME,
        "count_pcre_head_d_s_version_a118666c8cfb344b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::space_run(args = (8usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::alternating(args = (10usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a118666c8cfb344b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a118666c8cfb344b)]
    fn native_a118666c8cfb344b(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a118666c8cfb344b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2782087ce663ce8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2782087CE663CE8B,
        GROUP_NAME,
        "count_pcre_a_fa_f0_9_2782087ce663ce8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2782087ce663ce8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2782087ce663ce8b)]
    fn native_2782087ce663ce8b(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2782087ce663ce8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7a33dbc140e1c56c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7A33DBC140E1C56C,
        GROUP_NAME,
        "count_pcre_d_x_a_f0_7a33dbc140e1c56c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::space_run(args = (8usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::alternating(args = (10usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7a33dbc140e1c56c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7a33dbc140e1c56c)]
    fn native_7a33dbc140e1c56c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7a33dbc140e1c56c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a081d41bfb3c89e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A081D41BFB3C89E0,
        GROUP_NAME,
        "count_pcre_a_za_z_0_a081d41bfb3c89e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a081d41bfb3c89e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a081d41bfb3c89e0)]
    fn native_a081d41bfb3c89e0(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a081d41bfb3c89e0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f59d5007b1b7154(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1F59D5007B1B7154,
        GROUP_NAME,
        "count_pcre_a_z1_4_1_1f59d5007b1b7154"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f59d5007b1b7154)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f59d5007b1b7154)]
    fn native_1f59d5007b1b7154(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f59d5007b1b7154"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bda839c16e79eca1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BDA839C16E79ECA1,
        GROUP_NAME,
        "count_pcre_a_z_2_a_bda839c16e79eca1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::space_run(args = (8usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::alternating(args = (10usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bda839c16e79eca1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bda839c16e79eca1)]
    fn native_bda839c16e79eca1(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bda839c16e79eca1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2f9f74756f66ddac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2F9F74756F66DDAC,
        GROUP_NAME,
        "count_pcre_x0_0_9a_f_2f9f74756f66ddac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::space_run(args = (8usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::alternating(args = (10usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2f9f74756f66ddac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2f9f74756f66ddac)]
    fn native_2f9f74756f66ddac(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2f9f74756f66ddac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_33343cf448fd4f57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_33343CF448FD4F57,
        GROUP_NAME,
        "count_pcre_0_58_0_9_33343cf448fd4f57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::space_run(args = (8usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::alternating(args = (10usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_33343cf448fd4f57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_33343cf448fd4f57)]
    fn native_33343cf448fd4f57(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_33343cf448fd4f57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c905477333291f09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C905477333291F09,
        GROUP_NAME,
        "count_pcre_egimosxradlupcn_s_s_s_c905477333291f09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c905477333291f09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c905477333291f09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c905477333291f09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c905477333291f09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c905477333291f09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c905477333291f09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c905477333291f09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c905477333291f09)]
    #[bench::space_run(args = (8usize), setup = setup_native_c905477333291f09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c905477333291f09)]
    #[bench::alternating(args = (10usize), setup = setup_native_c905477333291f09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c905477333291f09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c905477333291f09)]
    fn native_c905477333291f09(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c905477333291f09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9f699feb68ac912c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_9F699FEB68AC912C, GROUP_NAME, "count_pcre_s_s_9f699feb68ac912c")]
    #[bench::empty(args = (0usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::space_run(args = (8usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::alternating(args = (10usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9f699feb68ac912c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9f699feb68ac912c)]
    fn native_9f699feb68ac912c(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9f699feb68ac912c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_84ec91a12b7c52e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_84EC91A12B7C52E3,
        GROUP_NAME,
        "count_pcre_pattern_84ec91a12b7c52e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_84ec91a12b7c52e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_84ec91a12b7c52e3)]
    fn native_84ec91a12b7c52e3(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_84ec91a12b7c52e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fbb154c5fd974d5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FBB154C5FD974D5E,
        GROUP_NAME,
        "count_pcre_pattern_fbb154c5fd974d5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::space_run(args = (8usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::alternating(args = (10usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fbb154c5fd974d5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fbb154c5fd974d5e)]
    fn native_fbb154c5fd974d5e(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fbb154c5fd974d5e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c7c4cbc7fba90d41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C7C4CBC7FBA90D41,
        GROUP_NAME,
        "count_pcre_href_src_http_ftp_c7c4cbc7fba90d41"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::space_run(args = (8usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::alternating(args = (10usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c7c4cbc7fba90d41)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c7c4cbc7fba90d41)]
    fn native_c7c4cbc7fba90d41(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c7c4cbc7fba90d41"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1122a991ae7d72cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1122A991AE7D72CD,
        GROUP_NAME,
        "count_pcre_d_a_z_a_1122a991ae7d72cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1122a991ae7d72cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1122a991ae7d72cd)]
    fn native_1122a991ae7d72cd(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1122a991ae7d72cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dbef403ef5e88d83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_DBEF403EF5E88D83, GROUP_NAME, "count_pcre_a_z_dbef403ef5e88d83")]
    #[bench::empty(args = (0usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::space_run(args = (8usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::alternating(args = (10usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dbef403ef5e88d83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dbef403ef5e88d83)]
    fn native_dbef403ef5e88d83(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dbef403ef5e88d83"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66e08cd7a275dfae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66E08CD7A275DFAE,
        GROUP_NAME,
        "count_pcre_s_internal_s_66e08cd7a275dfae"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::space_run(args = (8usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::alternating(args = (10usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66e08cd7a275dfae)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66e08cd7a275dfae)]
    fn native_66e08cd7a275dfae(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66e08cd7a275dfae"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f75d649267490507(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_F75D649267490507, GROUP_NAME, "count_pcre_s_f75d649267490507")]
    #[bench::empty(args = (0usize), setup = setup_native_f75d649267490507)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f75d649267490507)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f75d649267490507)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f75d649267490507)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f75d649267490507)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f75d649267490507)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f75d649267490507)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f75d649267490507)]
    #[bench::space_run(args = (8usize), setup = setup_native_f75d649267490507)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f75d649267490507)]
    #[bench::alternating(args = (10usize), setup = setup_native_f75d649267490507)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f75d649267490507)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f75d649267490507)]
    fn native_f75d649267490507(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f75d649267490507"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a105f63e5b56c5e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A105F63E5B56C5E3,
        GROUP_NAME,
        "count_pcre_img_s_img_n_a105f63e5b56c5e3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::space_run(args = (8usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::alternating(args = (10usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a105f63e5b56c5e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a105f63e5b56c5e3)]
    fn native_a105f63e5b56c5e3(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a105f63e5b56c5e3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8d685a04e5e6905e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8D685A04E5E6905E,
        GROUP_NAME,
        "count_pcre_template_s_8d685a04e5e6905e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::space_run(args = (8usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::alternating(args = (10usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8d685a04e5e6905e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8d685a04e5e6905e)]
    fn native_8d685a04e5e6905e(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8d685a04e5e6905e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d4c3366eaeed6ff5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D4C3366EAEED6FF5,
        GROUP_NAME,
        "count_pcre_template_s_d4c3366eaeed6ff5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::space_run(args = (8usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::alternating(args = (10usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d4c3366eaeed6ff5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d4c3366eaeed6ff5)]
    fn native_d4c3366eaeed6ff5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d4c3366eaeed6ff5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a2a69a4132abf772(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A2A69A4132ABF772,
        GROUP_NAME,
        "count_pcre_template_template_a2a69a4132abf772"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::space_run(args = (8usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::alternating(args = (10usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a2a69a4132abf772)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a2a69a4132abf772)]
    fn native_a2a69a4132abf772(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a2a69a4132abf772"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9e9320b4b1d7c822(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9E9320B4B1D7C822,
        GROUP_NAME,
        "count_pcre_style_b_s_9e9320b4b1d7c822"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::space_run(args = (8usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::alternating(args = (10usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9e9320b4b1d7c822)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9e9320b4b1d7c822)]
    fn native_9e9320b4b1d7c822(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9e9320b4b1d7c822"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8f87c5a69d362864(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8F87C5A69D362864,
        GROUP_NAME,
        "count_pcre_template_b_lang_haml_8f87c5a69d362864"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::space_run(args = (8usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::alternating(args = (10usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8f87c5a69d362864)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8f87c5a69d362864)]
    fn native_8f87c5a69d362864(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8f87c5a69d362864"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9d95c312721b9436(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9D95C312721B9436,
        GROUP_NAME,
        "count_pcre_template_b_lang_slim_9d95c312721b9436"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9d95c312721b9436)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9d95c312721b9436)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9d95c312721b9436)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9d95c312721b9436)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9d95c312721b9436)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9d95c312721b9436)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9d95c312721b9436)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9d95c312721b9436)]
    #[bench::space_run(args = (8usize), setup = setup_native_9d95c312721b9436)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9d95c312721b9436)]
    #[bench::alternating(args = (10usize), setup = setup_native_9d95c312721b9436)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9d95c312721b9436)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9d95c312721b9436)]
    fn native_9d95c312721b9436(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9d95c312721b9436"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc5ad90d933290ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC5AD90D933290CE,
        GROUP_NAME,
        "count_pcre_template_b_lang_slm_dc5ad90d933290ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc5ad90d933290ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc5ad90d933290ce)]
    fn native_dc5ad90d933290ce(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc5ad90d933290ce"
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
                criterion::BenchmarkId::new(NATIVE_34027A6BEEFCFF25.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_34027a6beefcff25(regime);
                    bencher.iter(|| native_34027a6beefcff25(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D0152245B7AA02F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d0152245b7aa02f6(regime);
                    bencher.iter(|| native_d0152245b7aa02f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_541A1A6022D25F6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_541a1a6022d25f6b(regime);
                    bencher.iter(|| native_541a1a6022d25f6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8A4B79D2E5EE18C4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8a4b79d2e5ee18c4(regime);
                    bencher.iter(|| native_8a4b79d2e5ee18c4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F9D2E3F11B5FF7E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f9d2e3f11b5ff7e5(regime);
                    bencher.iter(|| native_f9d2e3f11b5ff7e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_789ADAF0991BBF47.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_789adaf0991bbf47(regime);
                    bencher.iter(|| native_789adaf0991bbf47(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_37B4D797C0F1E2D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_37b4d797c0f1e2d1(regime);
                    bencher.iter(|| native_37b4d797c0f1e2d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A118666C8CFB344B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a118666c8cfb344b(regime);
                    bencher.iter(|| native_a118666c8cfb344b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2782087CE663CE8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2782087ce663ce8b(regime);
                    bencher.iter(|| native_2782087ce663ce8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7A33DBC140E1C56C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7a33dbc140e1c56c(regime);
                    bencher.iter(|| native_7a33dbc140e1c56c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A081D41BFB3C89E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a081d41bfb3c89e0(regime);
                    bencher.iter(|| native_a081d41bfb3c89e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F59D5007B1B7154.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f59d5007b1b7154(regime);
                    bencher.iter(|| native_1f59d5007b1b7154(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BDA839C16E79ECA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bda839c16e79eca1(regime);
                    bencher.iter(|| native_bda839c16e79eca1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2F9F74756F66DDAC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2f9f74756f66ddac(regime);
                    bencher.iter(|| native_2f9f74756f66ddac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_33343CF448FD4F57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_33343cf448fd4f57(regime);
                    bencher.iter(|| native_33343cf448fd4f57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C905477333291F09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c905477333291f09(regime);
                    bencher.iter(|| native_c905477333291f09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9F699FEB68AC912C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9f699feb68ac912c(regime);
                    bencher.iter(|| native_9f699feb68ac912c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_84EC91A12B7C52E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_84ec91a12b7c52e3(regime);
                    bencher.iter(|| native_84ec91a12b7c52e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FBB154C5FD974D5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fbb154c5fd974d5e(regime);
                    bencher.iter(|| native_fbb154c5fd974d5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C7C4CBC7FBA90D41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c7c4cbc7fba90d41(regime);
                    bencher.iter(|| native_c7c4cbc7fba90d41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1122A991AE7D72CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1122a991ae7d72cd(regime);
                    bencher.iter(|| native_1122a991ae7d72cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DBEF403EF5E88D83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dbef403ef5e88d83(regime);
                    bencher.iter(|| native_dbef403ef5e88d83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66E08CD7A275DFAE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66e08cd7a275dfae(regime);
                    bencher.iter(|| native_66e08cd7a275dfae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F75D649267490507.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f75d649267490507(regime);
                    bencher.iter(|| native_f75d649267490507(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A105F63E5B56C5E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a105f63e5b56c5e3(regime);
                    bencher.iter(|| native_a105f63e5b56c5e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8D685A04E5E6905E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8d685a04e5e6905e(regime);
                    bencher.iter(|| native_8d685a04e5e6905e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D4C3366EAEED6FF5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d4c3366eaeed6ff5(regime);
                    bencher.iter(|| native_d4c3366eaeed6ff5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A2A69A4132ABF772.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a2a69a4132abf772(regime);
                    bencher.iter(|| native_a2a69a4132abf772(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9E9320B4B1D7C822.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9e9320b4b1d7c822(regime);
                    bencher.iter(|| native_9e9320b4b1d7c822(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8F87C5A69D362864.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8f87c5a69d362864(regime);
                    bencher.iter(|| native_8f87c5a69d362864(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9D95C312721B9436.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9d95c312721b9436(regime);
                    bencher.iter(|| native_9d95c312721b9436(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC5AD90D933290CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc5ad90d933290ce(regime);
                    bencher.iter(|| native_dc5ad90d933290ce(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_34027A6BEEFCFF25 , NATIVE_D0152245B7AA02F6 , NATIVE_541A1A6022D25F6B , NATIVE_8A4B79D2E5EE18C4 , NATIVE_F9D2E3F11B5FF7E5 , NATIVE_789ADAF0991BBF47 , NATIVE_37B4D797C0F1E2D1 , NATIVE_A118666C8CFB344B , NATIVE_2782087CE663CE8B , NATIVE_7A33DBC140E1C56C , NATIVE_A081D41BFB3C89E0 , NATIVE_1F59D5007B1B7154 , NATIVE_BDA839C16E79ECA1 , NATIVE_2F9F74756F66DDAC , NATIVE_33343CF448FD4F57 , NATIVE_C905477333291F09 , NATIVE_9F699FEB68AC912C , NATIVE_84EC91A12B7C52E3 , NATIVE_FBB154C5FD974D5E , NATIVE_C7C4CBC7FBA90D41 , NATIVE_1122A991AE7D72CD , NATIVE_DBEF403EF5E88D83 , NATIVE_66E08CD7A275DFAE , NATIVE_F75D649267490507 , NATIVE_A105F63E5B56C5E3 , NATIVE_8D685A04E5E6905E , NATIVE_D4C3366EAEED6FF5 , NATIVE_A2A69A4132ABF772 , NATIVE_9E9320B4B1D7C822 , NATIVE_8F87C5A69D362864 , NATIVE_9D95C312721B9436 , NATIVE_DC5AD90D933290CE] , } , } ,);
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
