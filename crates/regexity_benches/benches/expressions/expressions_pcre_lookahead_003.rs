//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_lookahead_003";
regexity::regex!(Native0, "\\((?!\\s*select)[^(]*?\\)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Native1,
    "\\)(?:\\s*(:)\\s*(.+?)(?=\\s*\\b(?:([^\\w.,<])|\\)>)\\s*\\w|\\s*)$)?",
    dialect = Pcre
);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(
    Native2,
    "\\.(?:[1-9](?![0-9])[a-z_0-9]*|0p|n|man|mdoc)(?:\\.in)?$",
    dialect = Pcre
);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Native3, "\\.(?=[^\\.]*$)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Native4,
    "\\A(?![A-Z0-9])(?:[[:alnum:]_]|[^\\0-\\177])+\\z",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Native5,
    "\\A(?:\\S+(?::\\S*)?@)?(?:(?!10(?:\\.\\d{1,3}){3})(?!127(?:\\.\\d{1,3}){3})(?!169\\.254(?:\\.\\d{1,3}){2})(?!192\\.168(?:\\.\\d{1,3}){2})(?!172\\.(?:1[6-9]|2\\d|3[0-1])(?:\\.\\d{1,3}){2})(?:[1-9]\\d?|1\\d\\d|2[01]\\d|22[0-3])(?:\\.(?:1?\\d{1,2}|2[0-4]\\d|25[0-5])){2}(?:\\.(?:[1-9]\\d?|1\\d\\d|2[0-4]\\d|25[0-4]))|(?:(?:[a-z\\u00a1-\\uffff0-9]+-?)*[a-z\\u00a1-\\uffff0-9]+)(?:\\.(?:[a-z\\u00a1-\\uffff0-9]+-?)*[a-z\\u00a1-\\uffff0-9]+)*(?:\\.(?:[a-z\\u00a1-\\uffff]{2,})))(?::\\d{2,5})?(?:/[^\\s]*)?\\z",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Native6,
    "\\A.+[/:](?<remote_repository>[^/:]+/[^/:]+?(?=\\.git/*\\Z|/*\\Z))",
    dialect = Pcre
);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(
    Native7,
    "\\Ahttps://downloads\\.sourceforge\\.net/(?!(project|sourceforge)/)",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Native8,
    "\\Ahttps://files\\.pythonhosted\\.org/packages/(?:[^/]+/){3}(?![^/]+\\.whl\\z)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Native9, "\\G((?:\\\\\\\\)+)(?=\\\\?(\")?)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Native10,
    "\\b(?!\\d{4}\\.\\d{1,2}\\.\\d{1,2}\\b)(\\d+)(?:\\.\\d+){2,}\\b",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Native11, "\\b(?=qr\\s*(?!=>)[^\\s\\w])", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Native12, "\\b(?i)[A-Za-z]+\\s*(?=\\()", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Native13,
    "\\b(anyframe)\\b\\s*(->)?\\s*(?:([a-zA-Z_][\\w.]*|@\\\".+\\\")\\b(?!\\s*\\())?",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Native14,
    "\\b(private|public|protected|abstract|default(?!=:)|static|final|volatile|const|extends|implements|synchronized)\\b",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Native15,
    "\\b(fn|type|enum|struct|union|interface|map|assert|sizeof|typeof|__offsetof)\\b(?=\\s*\\()",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Native16,
    "\\b(as|in|is|or|break|continue|default|unsafe|match|if|else|for|go|spawn|goto|defer|return|shared|select|rlock|lock|atomic|asm)\\b(?=\\s*\\()",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Native17, "\\b.(?!\\p{Lu})", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Native18, "\\n.*?@@HIDDEN@@.*?(?=\\n)", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Native19, "\\s(?=(?:[^\"]|\"[^\"]*\")*$)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Native20, "\\s*,\\s*(?![^()]*\\))", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Native21, "\\|(?![^\\[]*\\])", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Native22, "^((?!oProxyCommand).)*$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Native23,
    "^((?!javascript|data)(?:\\w|\\.|-)+?):",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Native24,
    "^(?!.*\\/\\/)[a-z0-9\\_][a-z0-9\\_\\-\\/]*$",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Native25,
    "^(?:(?!.*sessionid)|(?!.*sign)|(?!.*session_index))",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Native26, "^(?:\\w+\\.)*osdn\\.jp(?=/|$)", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Native27, "^(?=(import|export)\\b)", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Native28,
    "^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)(\\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)*$",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Native29, "^(?=<([a-z]|[A-Z]))", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Native30, "^(?==[a-zA-Z]+)", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Native31, "^(?=[\\d+\\-.eE\\s]+$)(?=.*\\d)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6374usize,
        id: "3853d6f3e8ec557d",
        pattern: "\\((?!\\s*select)[^(]*?\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-wpdb.php",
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
            "regex parse error:\n    \\((?!\\s*select)[^(]*?\\)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 1usize,
        index: 6550usize,
        id: "ef19e6f37147f82d",
        pattern: "\\)(?:\\s*(:)\\s*(.+?)(?=\\s*\\b(?:([^\\w.,<])|\\)>)\\s*\\w|\\s*)$)?",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/NightrainsRbx/RobloxLsp/blob/772b521ab63256bf93bbaa22218d985d8191649d/syntaxes/lua.tmLanguage.json",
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
            "regex parse error:\n    \\)(?:\\s*(:)\\s*(.+?)(?=\\s*\\b(?:([^\\w.,<])|\\)>)\\s*\\w|\\s*)$)?\n                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 2usize,
        index: 6594usize,
        id: "499bcf11d23539c3",
        pattern: "\\.(?:[1-9](?![0-9])[a-z_0-9]*|0p|n|man|mdoc)(?:\\.in)?$",
        engine: "Ruby Onigmo",
        url: "https://github.com/github-linguist/linguist/blob/8c837ad4158385a01d394238e185592f6687ac20/lib/linguist/strategy/manpage.rb",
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
            "regex parse error:\n    \\.(?:[1-9](?![0-9])[a-z_0-9]*|0p|n|man|mdoc)(?:\\.in)?$\n              ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 3usize,
        index: 6621usize,
        id: "eab3ac62ddc4dfd2",
        pattern: "\\.(?=[^\\.]*$)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/zipdownload/zipdownload.php",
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
            "regex parse error:\n    \\.(?=[^\\.]*$)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 4usize,
        index: 6986usize,
        id: "3228322638a70fc4",
        pattern: "\\A(?![A-Z0-9])(?:[[:alnum:]_]|[^\\0-\\177])+\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionview/lib/action_view/template.rb",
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
            "regex parse error:\n    \\A(?![A-Z0-9])(?:[[:alnum:]_]|[^\\0-\\177])+\\z\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 5usize,
        index: 6996usize,
        id: "b922e6b90f7c18ee",
        pattern: "\\A(?:\\S+(?::\\S*)?@)?(?:(?!10(?:\\.\\d{1,3}){3})(?!127(?:\\.\\d{1,3}){3})(?!169\\.254(?:\\.\\d{1,3}){2})(?!192\\.168(?:\\.\\d{1,3}){2})(?!172\\.(?:1[6-9]|2\\d|3[0-1])(?:\\.\\d{1,3}){2})(?:[1-9]\\d?|1\\d\\d|2[01]\\d|22[0-3])(?:\\.(?:1?\\d{1,2}|2[0-4]\\d|25[0-5])){2}(?:\\.(?:[1-9]\\d?|1\\d\\d|2[0-4]\\d|25[0-4]))|(?:(?:[a-z\\u00a1-\\uffff0-9]+-?)*[a-z\\u00a1-\\uffff0-9]+)(?:\\.(?:[a-z\\u00a1-\\uffff0-9]+-?)*[a-z\\u00a1-\\uffff0-9]+)*(?:\\.(?:[a-z\\u00a1-\\uffff]{2,})))(?::\\d{2,5})?(?:/[^\\s]*)?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/lib/data_update_scripts/20200904141057_cleanup_articles_with_invalid_feed_source_url.rb",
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
            "regex parse error:\n    \\A(?:\\S+(?::\\S*)?@)?(?:(?!10(?:\\.\\d{1,3}){3})(?!127(?:\\.\\d{1,3}){3})(?!169\\.254(?:\\.\\d{1,3}){2})(?!192\\.168(?:\\.\\d{1,3}){2})(?!172\\.(?:1[6-9]|2\\d|3[0-1])(?:\\.\\d{1,3}){2})(?:[1-9]\\d?|1\\d\\d|2[01]\\d|22[0-3])(?:\\.(?:1?\\d{1,2}|2[0-4]\\d|25[0-5])){2}(?:\\.(?:[1-9]\\d?|1\\d\\d|2[0-4]\\d|25[0-4]))|(?:(?:[a-z\\u00a1-\\uffff0-9]+-?)*[a-z\\u00a1-\\uffff0-9]+)(?:\\.(?:[a-z\\u00a1-\\uffff0-9]+-?)*[a-z\\u00a1-\\uffff0-9]+)*(?:\\.(?:[a-z\\u00a1-\\uffff]{2,})))(?::\\d{2,5})?(?:/[^\\s]*)?\\z\n                           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 6usize,
        index: 7062usize,
        id: "bb7ec3775d755b8e",
        pattern: "\\A.+[/:](?<remote_repository>[^/:]+/[^/:]+?(?=\\.git/*\\Z|/*\\Z))",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/tap_constants.rb",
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
            "regex parse error:\n    \\A.+[/:](?<remote_repository>[^/:]+/[^/:]+?(?=\\.git/*\\Z|/*\\Z))\n                                               ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 7usize,
        index: 7227usize,
        id: "69585cf6404ba1a2",
        pattern: "\\Ahttps://downloads\\.sourceforge\\.net/(?!(project|sourceforge)/)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
            "regex parse error:\n    \\Ahttps://downloads\\.sourceforge\\.net/(?!(project|sourceforge)/)\n                                          ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 8usize,
        index: 7228usize,
        id: "e3cdea3b9f1e7ef8",
        pattern: "\\Ahttps://files\\.pythonhosted\\.org/packages/(?:[^/]+/){3}(?![^/]+\\.whl\\z)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
            "regex parse error:\n    \\Ahttps://files\\.pythonhosted\\.org/packages/(?:[^/]+/){3}(?![^/]+\\.whl\\z)\n                                                             ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 9usize,
        index: 7283usize,
        id: "c1e07c861040ce62",
        pattern: "\\G((?:\\\\\\\\)+)(?=\\\\?(\")?)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/Win32/ShellQuote.pm",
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
            "regex parse error:\n    \\G((?:\\\\\\\\)+)(?=\\\\?(\")?)\n    ^^\nerror: unrecognized escape sequence",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 10usize,
        index: 14819usize,
        id: "e28c14712cbbbe4b",
        pattern: "\\b(?!\\d{4}\\.\\d{1,2}\\.\\d{1,2}\\b)(\\d+)(?:\\.\\d+){2,}\\b",
        engine: "Rust fancy-regex",
        url: "https://github.com/Revolab-Sdn-Bhd/revo-norm/blob/7842f290a19ba3e0f35e8a8de40aad510454604d/revonorm-core/src/entities.rs#L115",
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
            "regex parse error:\n    \\b(?!\\d{4}\\.\\d{1,2}\\.\\d{1,2}\\b)(\\d+)(?:\\.\\d+){2,}\\b\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 11usize,
        index: 7620usize,
        id: "f55d19be9b518ea2",
        pattern: "\\b(?=qr\\s*(?!=>)[^\\s\\w])",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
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
            "regex parse error:\n    \\b(?=qr\\s*(?!=>)[^\\s\\w])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 12usize,
        index: 7624usize,
        id: "fa9a167f6f73ed95",
        pattern: "\\b(?i)[A-Za-z]+\\s*(?=\\()",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
            "regex parse error:\n    \\b(?i)[A-Za-z]+\\s*(?=\\()\n                      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 13usize,
        index: 7673usize,
        id: "a8d096be84e72025",
        pattern: "\\b(anyframe)\\b\\s*(->)?\\s*(?:([a-zA-Z_][\\w.]*|@\\\".+\\\")\\b(?!\\s*\\())?",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ziglang/sublime-zig-language/blob/c16d871ccccb3749f5a4b824f3fd44b143114565/Syntaxes/Zig.tmLanguage.json",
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
            "regex parse error:\n    \\b(anyframe)\\b\\s*(->)?\\s*(?:([a-zA-Z_][\\w.]*|@\\\".+\\\")\\b(?!\\s*\\())?\n                                                           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 14usize,
        index: 7736usize,
        id: "4916b08636839999",
        pattern: "\\b(private|public|protected|abstract|default(?!=:)|static|final|volatile|const|extends|implements|synchronized)\\b",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/georgewfraser/java-language-server/blob/58daaa29a0e2fe22764283607da6801cf8b493b9/lib/java.tmLanguage.json",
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
            "regex parse error:\n    \\b(private|public|protected|abstract|default(?!=:)|static|final|volatile|const|extends|implements|synchronized)\\b\n                                                ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 15usize,
        index: 7699usize,
        id: "686c34c8f7ffa0cd",
        pattern: "\\b(fn|type|enum|struct|union|interface|map|assert|sizeof|typeof|__offsetof)\\b(?=\\s*\\()",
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
            "regex parse error:\n    \\b(fn|type|enum|struct|union|interface|map|assert|sizeof|typeof|__offsetof)\\b(?=\\s*\\()\n                                                                                 ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 16usize,
        index: 7675usize,
        id: "4ac6f828b2a8d656",
        pattern: "\\b(as|in|is|or|break|continue|default|unsafe|match|if|else|for|go|spawn|goto|defer|return|shared|select|rlock|lock|atomic|asm)\\b(?=\\s*\\()",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/vlang/vscode-vlang/blob/cd91c608ea6852ec2f258a3552d27d65f665f470/syntaxes/v.tmLanguage.json",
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
            "regex parse error:\n    \\b(as|in|is|or|break|continue|default|unsafe|match|if|else|for|go|spawn|goto|defer|return|shared|select|rlock|lock|atomic|asm)\\b(?=\\s*\\()\n                                                                                                                                    ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 17usize,
        index: 7757usize,
        id: "55be6933f0c57957",
        pattern: "\\b.(?!\\p{Lu})",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/String/AbstractUnicodeString.php",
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
            "regex parse error:\n    \\b.(?!\\p{Lu})\n       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 18usize,
        index: 8070usize,
        id: "7d820216601df9bc",
        pattern: "\\n.*?@@HIDDEN@@.*?(?=\\n)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cli/parser.rb",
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
            "regex parse error:\n    \\n.*?@@HIDDEN@@.*?(?=\\n)\n                      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 19usize,
        index: 8151usize,
        id: "e3cc6dc76d029987",
        pattern: "\\s(?=(?:[^\"]|\"[^\"]*\")*$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
            "regex parse error:\n    \\s(?=(?:[^\"]|\"[^\"]*\")*$)\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 20usize,
        index: 8219usize,
        id: "2cfa683d24e112e6",
        pattern: "\\s*,\\s*(?![^()]*\\))",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/Controller.php",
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
            "regex parse error:\n    \\s*,\\s*(?![^()]*\\))\n           ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 21usize,
        index: 8543usize,
        id: "1cc6cbc6e2f4ecfe",
        pattern: "\\|(?![^\\[]*\\])",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Form_validation.php",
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
            "regex parse error:\n    \\|(?![^\\[]*\\])\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 22usize,
        index: 8765usize,
        id: "d70aca01c4343479",
        pattern: "^((?!oProxyCommand).)*$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
            "regex parse error:\n    ^((?!oProxyCommand).)*$\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 23usize,
        index: 8764usize,
        id: "d1c3e587785fec36",
        pattern: "^((?!javascript|data)(?:\\w|\\.|-)+?):",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/URI.pm",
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
            "regex parse error:\n    ^((?!javascript|data)(?:\\w|\\.|-)+?):\n      ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 24usize,
        index: 8993usize,
        id: "cb061812d89c909e",
        pattern: "^(?!.*\\/\\/)[a-z0-9\\_][a-z0-9\\_\\-\\/]*$",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/backend/classes/Controller.php",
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
            "regex parse error:\n    ^(?!.*\\/\\/)[a-z0-9\\_][a-z0-9\\_\\-\\/]*$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 25usize,
        index: 9014usize,
        id: "53ea4e9369c36873",
        pattern: "^(?:(?!.*sessionid)|(?!.*sign)|(?!.*session_index))",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/CVE-2022-23131/cve-2022-23131.rules",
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
            "regex parse error:\n    ^(?:(?!.*sessionid)|(?!.*sign)|(?!.*session_index))\n        ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 26usize,
        index: 9227usize,
        id: "8e2eef4532f07a57",
        pattern: "^(?:\\w+\\.)*osdn\\.jp(?=/|$)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/cask/audit.rb",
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
            "regex parse error:\n    ^(?:\\w+\\.)*osdn\\.jp(?=/|$)\n                       ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 27usize,
        index: 9463usize,
        id: "09f03097d3c02dda",
        pattern: "^(?=(import|export)\\b)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/silvenon/vscode-mdx/blob/52890af8669f99bc7d8b1626e518ca8ed4445a47/syntaxes/mdx.tmLanguage.json",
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
            "regex parse error:\n    ^(?=(import|export)\\b)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 28usize,
        index: 9465usize,
        id: "c14d99423f20899b",
        pattern: "^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)(\\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)*$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/Http/EgressHostValidator.php",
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
            "regex parse error:\n    ^(?=.{1,253}$)([a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)(\\.[a-z0-9]([a-z0-9-]{0,61}[a-z0-9])?)*$\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 29usize,
        index: 9466usize,
        id: "3c80eaa286f003cf",
        pattern: "^(?=<([a-z]|[A-Z]))",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/silvenon/vscode-mdx/blob/52890af8669f99bc7d8b1626e518ca8ed4445a47/syntaxes/mdx.tmLanguage.json",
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
            "regex parse error:\n    ^(?=<([a-z]|[A-Z]))\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 30usize,
        index: 9467usize,
        id: "32469f7a58df1802",
        pattern: "^(?==[a-zA-Z]+)",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/bscan/PerlNavigator/blob/60360a31913316f58e196e8986dcc1447415d6cf/server/perl.tmLanguage.json",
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
            "regex parse error:\n    ^(?==[a-zA-Z]+)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
    support::Entry {
        local: 31usize,
        index: 9468usize,
        id: "14d1a0d7a061249b",
        pattern: "^(?=[\\d+\\-.eE\\s]+$)(?=.*\\d)",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/JsonPath/Tokenizer/JsonPathTokenizer.php",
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
            "regex parse error:\n    ^(?=[\\d+\\-.eE\\s]+$)(?=.*\\d)\n     ^^^\nerror: look-around, including look-ahead and look-behind, is not supported",
        ),
        inputs: OnceLock::new(),
        reference: OnceLock::new(),
    },
];
mod measurements {
    use super::*;
    fn setup_native_3853d6f3e8ec557d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3853D6F3E8EC557D,
        GROUP_NAME,
        "count_pcre_s_select_3853d6f3e8ec557d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::space_run(args = (8usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::alternating(args = (10usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3853d6f3e8ec557d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3853d6f3e8ec557d)]
    fn native_3853d6f3e8ec557d(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3853d6f3e8ec557d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ef19e6f37147f82d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EF19E6F37147F82D,
        GROUP_NAME,
        "count_pcre_s_s_s_b_ef19e6f37147f82d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ef19e6f37147f82d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ef19e6f37147f82d)]
    fn native_ef19e6f37147f82d(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ef19e6f37147f82d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_499bcf11d23539c3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_499BCF11D23539C3,
        GROUP_NAME,
        "count_pcre_1_9_0_9_499bcf11d23539c3"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::zero_run(args = (7usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::space_run(args = (8usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::newline_run(args = (9usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::alternating(args = (10usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_499bcf11d23539c3)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_499bcf11d23539c3)]
    fn native_499bcf11d23539c3(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_499bcf11d23539c3"
        );
        std::hint::black_box(result)
    }
    fn setup_native_eab3ac62ddc4dfd2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EAB3AC62DDC4DFD2,
        GROUP_NAME,
        "count_pcre_pattern_eab3ac62ddc4dfd2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::space_run(args = (8usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::alternating(args = (10usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_eab3ac62ddc4dfd2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_eab3ac62ddc4dfd2)]
    fn native_eab3ac62ddc4dfd2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_eab3ac62ddc4dfd2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3228322638a70fc4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3228322638A70FC4,
        GROUP_NAME,
        "count_pcre_a_a_z0_9_3228322638a70fc4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3228322638a70fc4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3228322638a70fc4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3228322638a70fc4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3228322638a70fc4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3228322638a70fc4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3228322638a70fc4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3228322638a70fc4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3228322638a70fc4)]
    #[bench::space_run(args = (8usize), setup = setup_native_3228322638a70fc4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3228322638a70fc4)]
    #[bench::alternating(args = (10usize), setup = setup_native_3228322638a70fc4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3228322638a70fc4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3228322638a70fc4)]
    fn native_3228322638a70fc4(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3228322638a70fc4"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b922e6b90f7c18ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B922E6B90F7C18EE,
        GROUP_NAME,
        "count_pcre_a_s_s_10_b922e6b90f7c18ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b922e6b90f7c18ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b922e6b90f7c18ee)]
    fn native_b922e6b90f7c18ee(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b922e6b90f7c18ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bb7ec3775d755b8e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BB7EC3775D755B8E,
        GROUP_NAME,
        "count_pcre_a_remote_repository_git_bb7ec3775d755b8e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::space_run(args = (8usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::alternating(args = (10usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bb7ec3775d755b8e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bb7ec3775d755b8e)]
    fn native_bb7ec3775d755b8e(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bb7ec3775d755b8e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69585cf6404ba1a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69585CF6404BA1A2,
        GROUP_NAME,
        "count_pcre_ahttps_downloads_sourceforge_69585cf6404ba1a2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69585cf6404ba1a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69585cf6404ba1a2)]
    fn native_69585cf6404ba1a2(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69585cf6404ba1a2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3cdea3b9f1e7ef8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E3CDEA3B9F1E7EF8,
        GROUP_NAME,
        "count_pcre_ahttps_files_pythonhosted_or_e3cdea3b9f1e7ef8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3cdea3b9f1e7ef8)]
    fn native_e3cdea3b9f1e7ef8(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3cdea3b9f1e7ef8"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c1e07c861040ce62(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_C1E07C861040CE62, GROUP_NAME, "count_pcre_g_c1e07c861040ce62")]
    #[bench::empty(args = (0usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::space_run(args = (8usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::alternating(args = (10usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c1e07c861040ce62)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c1e07c861040ce62)]
    fn native_c1e07c861040ce62(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c1e07c861040ce62"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e28c14712cbbbe4b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E28C14712CBBBE4B,
        GROUP_NAME,
        "count_pcre_b_d_4_d_e28c14712cbbbe4b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::space_run(args = (8usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::alternating(args = (10usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e28c14712cbbbe4b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e28c14712cbbbe4b)]
    fn native_e28c14712cbbbe4b(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e28c14712cbbbe4b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f55d19be9b518ea2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F55D19BE9B518EA2,
        GROUP_NAME,
        "count_pcre_b_qr_s_s_f55d19be9b518ea2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::space_run(args = (8usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::alternating(args = (10usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f55d19be9b518ea2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f55d19be9b518ea2)]
    fn native_f55d19be9b518ea2(input: support::Input) -> usize {
        let result = native_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f55d19be9b518ea2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fa9a167f6f73ed95(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FA9A167F6F73ED95,
        GROUP_NAME,
        "count_pcre_b_i_a_za_fa9a167f6f73ed95"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::space_run(args = (8usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::alternating(args = (10usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fa9a167f6f73ed95)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fa9a167f6f73ed95)]
    fn native_fa9a167f6f73ed95(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fa9a167f6f73ed95"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a8d096be84e72025(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A8D096BE84E72025,
        GROUP_NAME,
        "count_pcre_b_anyframe_b_s_a8d096be84e72025"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a8d096be84e72025)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a8d096be84e72025)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a8d096be84e72025)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a8d096be84e72025)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a8d096be84e72025)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a8d096be84e72025)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a8d096be84e72025)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a8d096be84e72025)]
    #[bench::space_run(args = (8usize), setup = setup_native_a8d096be84e72025)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a8d096be84e72025)]
    #[bench::alternating(args = (10usize), setup = setup_native_a8d096be84e72025)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a8d096be84e72025)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a8d096be84e72025)]
    fn native_a8d096be84e72025(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a8d096be84e72025"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4916b08636839999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4916B08636839999,
        GROUP_NAME,
        "count_pcre_b_private_public_protected_4916b08636839999"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4916b08636839999)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4916b08636839999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4916b08636839999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4916b08636839999)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4916b08636839999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4916b08636839999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4916b08636839999)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4916b08636839999)]
    #[bench::space_run(args = (8usize), setup = setup_native_4916b08636839999)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4916b08636839999)]
    #[bench::alternating(args = (10usize), setup = setup_native_4916b08636839999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4916b08636839999)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4916b08636839999)]
    fn native_4916b08636839999(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4916b08636839999"
        );
        std::hint::black_box(result)
    }
    fn setup_native_686c34c8f7ffa0cd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_686C34C8F7FFA0CD,
        GROUP_NAME,
        "count_pcre_b_fn_type_enum_686c34c8f7ffa0cd"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::space_run(args = (8usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::alternating(args = (10usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_686c34c8f7ffa0cd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_686c34c8f7ffa0cd)]
    fn native_686c34c8f7ffa0cd(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_686c34c8f7ffa0cd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_4ac6f828b2a8d656(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_4AC6F828B2A8D656,
        GROUP_NAME,
        "count_pcre_b_as_in_is_4ac6f828b2a8d656"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::zero_run(args = (7usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::space_run(args = (8usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::newline_run(args = (9usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::alternating(args = (10usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_4ac6f828b2a8d656)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_4ac6f828b2a8d656)]
    fn native_4ac6f828b2a8d656(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_4ac6f828b2a8d656"
        );
        std::hint::black_box(result)
    }
    fn setup_native_55be6933f0c57957(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_55BE6933F0C57957,
        GROUP_NAME,
        "count_pcre_b_p_lu_55be6933f0c57957"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_55be6933f0c57957)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_55be6933f0c57957)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_55be6933f0c57957)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_55be6933f0c57957)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_55be6933f0c57957)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_55be6933f0c57957)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_55be6933f0c57957)]
    #[bench::zero_run(args = (7usize), setup = setup_native_55be6933f0c57957)]
    #[bench::space_run(args = (8usize), setup = setup_native_55be6933f0c57957)]
    #[bench::newline_run(args = (9usize), setup = setup_native_55be6933f0c57957)]
    #[bench::alternating(args = (10usize), setup = setup_native_55be6933f0c57957)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_55be6933f0c57957)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_55be6933f0c57957)]
    fn native_55be6933f0c57957(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_55be6933f0c57957"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7d820216601df9bc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7D820216601DF9BC,
        GROUP_NAME,
        "count_pcre_n_hidden_n_7d820216601df9bc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7d820216601df9bc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7d820216601df9bc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7d820216601df9bc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7d820216601df9bc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7d820216601df9bc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7d820216601df9bc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7d820216601df9bc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7d820216601df9bc)]
    #[bench::space_run(args = (8usize), setup = setup_native_7d820216601df9bc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7d820216601df9bc)]
    #[bench::alternating(args = (10usize), setup = setup_native_7d820216601df9bc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7d820216601df9bc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7d820216601df9bc)]
    fn native_7d820216601df9bc(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7d820216601df9bc"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e3cc6dc76d029987(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_E3CC6DC76D029987, GROUP_NAME, "count_pcre_s_e3cc6dc76d029987")]
    #[bench::empty(args = (0usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::space_run(args = (8usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::alternating(args = (10usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e3cc6dc76d029987)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e3cc6dc76d029987)]
    fn native_e3cc6dc76d029987(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e3cc6dc76d029987"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2cfa683d24e112e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_2CFA683D24E112E6, GROUP_NAME, "count_pcre_s_s_2cfa683d24e112e6")]
    #[bench::empty(args = (0usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::space_run(args = (8usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::alternating(args = (10usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2cfa683d24e112e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2cfa683d24e112e6)]
    fn native_2cfa683d24e112e6(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2cfa683d24e112e6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1cc6cbc6e2f4ecfe(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1CC6CBC6E2F4ECFE,
        GROUP_NAME,
        "count_pcre_pattern_1cc6cbc6e2f4ecfe"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::space_run(args = (8usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::alternating(args = (10usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1cc6cbc6e2f4ecfe)]
    fn native_1cc6cbc6e2f4ecfe(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1cc6cbc6e2f4ecfe"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d70aca01c4343479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D70ACA01C4343479,
        GROUP_NAME,
        "count_pcre_oproxycommand_d70aca01c4343479"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d70aca01c4343479)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d70aca01c4343479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d70aca01c4343479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d70aca01c4343479)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d70aca01c4343479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d70aca01c4343479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d70aca01c4343479)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d70aca01c4343479)]
    #[bench::space_run(args = (8usize), setup = setup_native_d70aca01c4343479)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d70aca01c4343479)]
    #[bench::alternating(args = (10usize), setup = setup_native_d70aca01c4343479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d70aca01c4343479)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d70aca01c4343479)]
    fn native_d70aca01c4343479(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d70aca01c4343479"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d1c3e587785fec36(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D1C3E587785FEC36,
        GROUP_NAME,
        "count_pcre_javascript_data_w_d1c3e587785fec36"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::space_run(args = (8usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::alternating(args = (10usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d1c3e587785fec36)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d1c3e587785fec36)]
    fn native_d1c3e587785fec36(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d1c3e587785fec36"
        );
        std::hint::black_box(result)
    }
    fn setup_native_cb061812d89c909e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CB061812D89C909E,
        GROUP_NAME,
        "count_pcre_a_z0_9_a_cb061812d89c909e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_cb061812d89c909e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_cb061812d89c909e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_cb061812d89c909e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_cb061812d89c909e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_cb061812d89c909e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_cb061812d89c909e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_cb061812d89c909e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_cb061812d89c909e)]
    #[bench::space_run(args = (8usize), setup = setup_native_cb061812d89c909e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_cb061812d89c909e)]
    #[bench::alternating(args = (10usize), setup = setup_native_cb061812d89c909e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_cb061812d89c909e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_cb061812d89c909e)]
    fn native_cb061812d89c909e(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_cb061812d89c909e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_53ea4e9369c36873(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_53EA4E9369C36873,
        GROUP_NAME,
        "count_pcre_sessionid_sign_session_index_53ea4e9369c36873"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::zero_run(args = (7usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::space_run(args = (8usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::newline_run(args = (9usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::alternating(args = (10usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_53ea4e9369c36873)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_53ea4e9369c36873)]
    fn native_53ea4e9369c36873(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_53ea4e9369c36873"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e2eef4532f07a57(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E2EEF4532F07A57,
        GROUP_NAME,
        "count_pcre_w_osdn_jp_8e2eef4532f07a57"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e2eef4532f07a57)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e2eef4532f07a57)]
    fn native_8e2eef4532f07a57(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e2eef4532f07a57"
        );
        std::hint::black_box(result)
    }
    fn setup_native_09f03097d3c02dda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_09F03097D3C02DDA,
        GROUP_NAME,
        "count_pcre_import_export_b_09f03097d3c02dda"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::zero_run(args = (7usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::space_run(args = (8usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::newline_run(args = (9usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::alternating(args = (10usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_09f03097d3c02dda)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_09f03097d3c02dda)]
    fn native_09f03097d3c02dda(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_09f03097d3c02dda"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c14d99423f20899b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C14D99423F20899B,
        GROUP_NAME,
        "count_pcre_1_253_a_z0_c14d99423f20899b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c14d99423f20899b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c14d99423f20899b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c14d99423f20899b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c14d99423f20899b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c14d99423f20899b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c14d99423f20899b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c14d99423f20899b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c14d99423f20899b)]
    #[bench::space_run(args = (8usize), setup = setup_native_c14d99423f20899b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c14d99423f20899b)]
    #[bench::alternating(args = (10usize), setup = setup_native_c14d99423f20899b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c14d99423f20899b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c14d99423f20899b)]
    fn native_c14d99423f20899b(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c14d99423f20899b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_3c80eaa286f003cf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_3C80EAA286F003CF,
        GROUP_NAME,
        "count_pcre_a_z_a_z_3c80eaa286f003cf"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::zero_run(args = (7usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::space_run(args = (8usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::newline_run(args = (9usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::alternating(args = (10usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_3c80eaa286f003cf)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_3c80eaa286f003cf)]
    fn native_3c80eaa286f003cf(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_3c80eaa286f003cf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_32469f7a58df1802(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32469F7A58DF1802,
        GROUP_NAME,
        "count_pcre_a_za_z_32469f7a58df1802"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32469f7a58df1802)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32469f7a58df1802)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32469f7a58df1802)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32469f7a58df1802)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32469f7a58df1802)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32469f7a58df1802)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32469f7a58df1802)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32469f7a58df1802)]
    #[bench::space_run(args = (8usize), setup = setup_native_32469f7a58df1802)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32469f7a58df1802)]
    #[bench::alternating(args = (10usize), setup = setup_native_32469f7a58df1802)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32469f7a58df1802)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32469f7a58df1802)]
    fn native_32469f7a58df1802(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32469f7a58df1802"
        );
        std::hint::black_box(result)
    }
    fn setup_native_14d1a0d7a061249b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_14D1A0D7A061249B,
        GROUP_NAME,
        "count_pcre_d_ee_s_d_14d1a0d7a061249b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::space_run(args = (8usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::alternating(args = (10usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_14d1a0d7a061249b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_14d1a0d7a061249b)]
    fn native_14d1a0d7a061249b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_14d1a0d7a061249b"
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
                criterion::BenchmarkId::new(NATIVE_3853D6F3E8EC557D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3853d6f3e8ec557d(regime);
                    bencher.iter(|| native_3853d6f3e8ec557d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EF19E6F37147F82D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ef19e6f37147f82d(regime);
                    bencher.iter(|| native_ef19e6f37147f82d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_499BCF11D23539C3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_499bcf11d23539c3(regime);
                    bencher.iter(|| native_499bcf11d23539c3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EAB3AC62DDC4DFD2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_eab3ac62ddc4dfd2(regime);
                    bencher.iter(|| native_eab3ac62ddc4dfd2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3228322638A70FC4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3228322638a70fc4(regime);
                    bencher.iter(|| native_3228322638a70fc4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B922E6B90F7C18EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b922e6b90f7c18ee(regime);
                    bencher.iter(|| native_b922e6b90f7c18ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BB7EC3775D755B8E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bb7ec3775d755b8e(regime);
                    bencher.iter(|| native_bb7ec3775d755b8e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69585CF6404BA1A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69585cf6404ba1a2(regime);
                    bencher.iter(|| native_69585cf6404ba1a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3CDEA3B9F1E7EF8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3cdea3b9f1e7ef8(regime);
                    bencher.iter(|| native_e3cdea3b9f1e7ef8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C1E07C861040CE62.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c1e07c861040ce62(regime);
                    bencher.iter(|| native_c1e07c861040ce62(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E28C14712CBBBE4B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e28c14712cbbbe4b(regime);
                    bencher.iter(|| native_e28c14712cbbbe4b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F55D19BE9B518EA2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f55d19be9b518ea2(regime);
                    bencher.iter(|| native_f55d19be9b518ea2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FA9A167F6F73ED95.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fa9a167f6f73ed95(regime);
                    bencher.iter(|| native_fa9a167f6f73ed95(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A8D096BE84E72025.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a8d096be84e72025(regime);
                    bencher.iter(|| native_a8d096be84e72025(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4916B08636839999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4916b08636839999(regime);
                    bencher.iter(|| native_4916b08636839999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_686C34C8F7FFA0CD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_686c34c8f7ffa0cd(regime);
                    bencher.iter(|| native_686c34c8f7ffa0cd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_4AC6F828B2A8D656.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_4ac6f828b2a8d656(regime);
                    bencher.iter(|| native_4ac6f828b2a8d656(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_55BE6933F0C57957.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_55be6933f0c57957(regime);
                    bencher.iter(|| native_55be6933f0c57957(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7D820216601DF9BC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7d820216601df9bc(regime);
                    bencher.iter(|| native_7d820216601df9bc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E3CC6DC76D029987.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e3cc6dc76d029987(regime);
                    bencher.iter(|| native_e3cc6dc76d029987(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2CFA683D24E112E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2cfa683d24e112e6(regime);
                    bencher.iter(|| native_2cfa683d24e112e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1CC6CBC6E2F4ECFE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1cc6cbc6e2f4ecfe(regime);
                    bencher.iter(|| native_1cc6cbc6e2f4ecfe(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D70ACA01C4343479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d70aca01c4343479(regime);
                    bencher.iter(|| native_d70aca01c4343479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D1C3E587785FEC36.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d1c3e587785fec36(regime);
                    bencher.iter(|| native_d1c3e587785fec36(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CB061812D89C909E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_cb061812d89c909e(regime);
                    bencher.iter(|| native_cb061812d89c909e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_53EA4E9369C36873.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_53ea4e9369c36873(regime);
                    bencher.iter(|| native_53ea4e9369c36873(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E2EEF4532F07A57.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e2eef4532f07a57(regime);
                    bencher.iter(|| native_8e2eef4532f07a57(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_09F03097D3C02DDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_09f03097d3c02dda(regime);
                    bencher.iter(|| native_09f03097d3c02dda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C14D99423F20899B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c14d99423f20899b(regime);
                    bencher.iter(|| native_c14d99423f20899b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_3C80EAA286F003CF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_3c80eaa286f003cf(regime);
                    bencher.iter(|| native_3c80eaa286f003cf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_32469F7A58DF1802.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32469f7a58df1802(regime);
                    bencher.iter(|| native_32469f7a58df1802(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_14D1A0D7A061249B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_14d1a0d7a061249b(regime);
                    bencher.iter(|| native_14d1a0d7a061249b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_3853D6F3E8EC557D , NATIVE_EF19E6F37147F82D , NATIVE_499BCF11D23539C3 , NATIVE_EAB3AC62DDC4DFD2 , NATIVE_3228322638A70FC4 , NATIVE_B922E6B90F7C18EE , NATIVE_BB7EC3775D755B8E , NATIVE_69585CF6404BA1A2 , NATIVE_E3CDEA3B9F1E7EF8 , NATIVE_C1E07C861040CE62 , NATIVE_E28C14712CBBBE4B , NATIVE_F55D19BE9B518EA2 , NATIVE_FA9A167F6F73ED95 , NATIVE_A8D096BE84E72025 , NATIVE_4916B08636839999 , NATIVE_686C34C8F7FFA0CD , NATIVE_4AC6F828B2A8D656 , NATIVE_55BE6933F0C57957 , NATIVE_7D820216601DF9BC , NATIVE_E3CC6DC76D029987 , NATIVE_2CFA683D24E112E6 , NATIVE_1CC6CBC6E2F4ECFE , NATIVE_D70ACA01C4343479 , NATIVE_D1C3E587785FEC36 , NATIVE_CB061812D89C909E , NATIVE_53EA4E9369C36873 , NATIVE_8E2EEF4532F07A57 , NATIVE_09F03097D3C02DDA , NATIVE_C14D99423F20899B , NATIVE_3C80EAA286F003CF , NATIVE_32469F7A58DF1802 , NATIVE_14D1A0D7A061249B] , } , } ,);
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
