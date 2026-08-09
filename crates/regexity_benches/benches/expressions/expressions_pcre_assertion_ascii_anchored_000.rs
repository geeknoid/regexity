//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_assertion_ascii_anchored_000";
regexity::regex!(Native0, "^\\(all messages as \\%\\)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\(all messages as \\%\\)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^\\* NAMESPACE ", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^\\* NAMESPACE ", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\(all messages\\)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\(all messages\\)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^http://wiki\\.freedesktop\\.org/", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^http://wiki\\.freedesktop\\.org/", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^>FGENESH:\\[exon\\]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^>FGENESH:\\[exon\\]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "\\AMicrosoft Visual C\\+\\+", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "\\AMicrosoft Visual C\\+\\+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^http://savannah\\.nongnu\\.org/", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^http://savannah\\.nongnu\\.org/", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^http://download\\.savannah\\.gnu\\.org/",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^http://download\\.savannah\\.gnu\\.org/",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^https://mirrors\\.kernel\\.org/debian/",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^https://mirrors\\.kernel\\.org/debian/",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(
    Native9,
    "^http://download-mirror\\.savannah\\.gnu\\.org/",
    dialect = Pcre
);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(
    Rust9,
    "^http://download-mirror\\.savannah\\.gnu\\.org/",
    dialect = Rust
);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^https://mirrors\\.ocf\\.berkeley\\.edu/debian/",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^https://mirrors\\.ocf\\.berkeley\\.edu/debian/",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "^# BEGIN BPS TAGGED BLOCK \\{\\{\\{",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "^# BEGIN BPS TAGGED BLOCK \\{\\{\\{",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^\\* CAPABILITY ", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^\\* CAPABILITY ", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "^http://mirrors\\.ocf\\.berkeley\\.edu/",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "^http://mirrors\\.ocf\\.berkeley\\.edu/",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^http://hackage\\.haskell\\.org/", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^http://hackage\\.haskell\\.org/", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^preg_match\\(\\): ", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^preg_match\\(\\): ", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^svn\\+http://", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^svn\\+http://", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "^%# BEGIN BPS TAGGED BLOCK \\{\\{\\{",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "^%# BEGIN BPS TAGGED BLOCK \\{\\{\\{",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^ftp://ftp\\.mirrorservice\\.org", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^ftp://ftp\\.mirrorservice\\.org", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "^\\nUnhandled perl error caught at toplevel:\\n\\n",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "^\\nUnhandled perl error caught at toplevel:\\n\\n",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "\\Ahttps://repo\\.hex\\.pm/tarballs/",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "\\Ahttps://repo\\.hex\\.pm/tarballs/",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^application/xhtml\\+xml", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^application/xhtml\\+xml", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^namespace phpstanturbo \\{$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^namespace phpstanturbo \\{$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^Try Run$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^Try Run$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\AMicrosoft Edge WebView2 Runtime\\z",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\AMicrosoft Edge WebView2 Runtime\\z",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "\\<%s UTC %s\\|%d\\|%s\\>", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "\\<%s UTC %s\\|%d\\|%s\\>", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\beval\\\"\\\"", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\beval\\\"\\\"", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\beval\\(", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\beval\\(", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "ESPN APP$", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "ESPN APP$", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\(\\.:format\\)$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\(\\.:format\\)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, " ^ \\$ \\# [{] ", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, " ^ \\$ \\# [{] ", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, " \\A \\$VERSION \\z ", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, " \\A \\$VERSION \\z ", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 11736usize,
        id: "22be2ce5afd1233c",
        pattern: "^\\(all messages as \\%\\)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/corpus-hourly",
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
        index: 11749usize,
        id: "44e1403d56b2ee90",
        pattern: "^\\* NAMESPACE ",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 11737usize,
        id: "4e649a662033c3f7",
        pattern: "^\\(all messages\\)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/masses/rule-qa/corpus-hourly",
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
        index: 12596usize,
        id: "56dab8448c534c3c",
        pattern: "^http://wiki\\.freedesktop\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 10621usize,
        id: "5820ebce3bbc3c81",
        pattern: "^>FGENESH:\\[exon\\]",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/Fgenesh.pm",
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
        index: 7081usize,
        id: "6c15299e4d07bd83",
        pattern: "\\AMicrosoft Visual C\\+\\+",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 12594usize,
        id: "6cfd6f9249992ed5",
        pattern: "^http://savannah\\.nongnu\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 12588usize,
        id: "6fd2b60ad428c9a4",
        pattern: "^http://download\\.savannah\\.gnu\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12609usize,
        id: "8119b432e641986a",
        pattern: "^https://mirrors\\.kernel\\.org/debian/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12587usize,
        id: "8e4d9e94bbfec81e",
        pattern: "^http://download-mirror\\.savannah\\.gnu\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12610usize,
        id: "930ef6efe43fbb5e",
        pattern: "^https://mirrors\\.ocf\\.berkeley\\.edu/debian/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 8639usize,
        id: "964008b56bd91762",
        pattern: "^# BEGIN BPS TAGGED BLOCK \\{\\{\\{",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/license_tag",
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
        index: 11748usize,
        id: "9939cdd6d25c6755",
        pattern: "^\\* CAPABILITY ",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 12593usize,
        id: "ad1c0ee118070541",
        pattern: "^http://mirrors\\.ocf\\.berkeley\\.edu/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12591usize,
        id: "adb54de6eea3fb6c",
        pattern: "^http://hackage\\.haskell\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12796usize,
        id: "ae970fef1723dc04",
        pattern: "^preg_match\\(\\): ",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Config/Validator.php",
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
        index: 12862usize,
        id: "b55330a86b5de771",
        pattern: "^svn\\+http://",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 8703usize,
        id: "c09c9db35a9dd391",
        pattern: "^%# BEGIN BPS TAGGED BLOCK \\{\\{\\{",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/devel/tools/license_tag",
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
        index: 12524usize,
        id: "cb8bf99524e0342f",
        pattern: "^ftp://ftp\\.mirrorservice\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 12007usize,
        id: "f04600da82bfd1eb",
        pattern: "^\\nUnhandled perl error caught at toplevel:\\n\\n",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/FromCPAN/Error.pm",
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
        index: 7236usize,
        id: "f15ca270707bb44e",
        pattern: "\\Ahttps://repo\\.hex\\.pm/tarballs/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 12378usize,
        id: "ffabb3b11780c67f",
        pattern: "^application/xhtml\\+xml",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/email_in.pl",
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
        index: 12728usize,
        id: "485d68cdf7e4a6d7",
        pattern: "^namespace phpstanturbo \\{$",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/turbo-ext/bin/side-by-side.php",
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
        index: 10868usize,
        id: "91e7493960bff399",
        pattern: "^Try Run$",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_AlMashreq.yar",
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
        index: 7080usize,
        id: "b69fa1d176f40088",
        pattern: "\\AMicrosoft Edge WebView2 Runtime\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/bundle/extensions/winget.rb",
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
        index: 6918usize,
        id: "ac0fb5d0db7ff7d6",
        pattern: "\\<%s UTC %s\\|%d\\|%s\\>",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_FinFisher_.yar",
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
        index: 7898usize,
        id: "12c193a98ea117a9",
        pattern: "\\beval\\\"\\\"",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 7899usize,
        id: "1a6f126c383bbc45",
        pattern: "\\beval\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 4817usize,
        id: "b1d55f6e72dd2930",
        pattern: "ESPN APP$",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 6525usize,
        id: "c0a9c528e1472985",
        pattern: "\\(\\.:format\\)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/actionpack/lib/action_dispatch/routing/mapper.rb",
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
        index: 217usize,
        id: "d7bad5d32abbb3d9",
        pattern: " ^ \\$ \\# [{] ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Variables/ProhibitPunctuationVars.pm",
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
        index: 198usize,
        id: "492065b04488553a",
        pattern: " \\A \\$VERSION \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Modules/RequireVersionVar.pm",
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
    fn setup_rust_22be2ce5afd1233c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_22BE2CE5AFD1233C,
        GROUP_NAME,
        "count_rust_all_messages_as_22be2ce5afd1233c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_22be2ce5afd1233c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_22be2ce5afd1233c)]
    fn rust_22be2ce5afd1233c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_22be2ce5afd1233c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_22be2ce5afd1233c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_22BE2CE5AFD1233C,
        GROUP_NAME,
        "count_rust_all_messages_as_22be2ce5afd1233c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_22be2ce5afd1233c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_22be2ce5afd1233c)]
    fn reference_22be2ce5afd1233c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_22be2ce5afd1233c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44e1403d56b2ee90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44E1403D56B2EE90,
        GROUP_NAME,
        "count_rust_namespace_44e1403d56b2ee90"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44e1403d56b2ee90)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44e1403d56b2ee90)]
    fn rust_44e1403d56b2ee90(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44e1403d56b2ee90"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44e1403d56b2ee90(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44E1403D56B2EE90,
        GROUP_NAME,
        "count_rust_namespace_44e1403d56b2ee90"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44e1403d56b2ee90)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44e1403d56b2ee90)]
    fn reference_44e1403d56b2ee90(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44e1403d56b2ee90"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e649a662033c3f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E649A662033C3F7,
        GROUP_NAME,
        "count_rust_all_messages_4e649a662033c3f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e649a662033c3f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e649a662033c3f7)]
    fn rust_4e649a662033c3f7(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e649a662033c3f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e649a662033c3f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E649A662033C3F7,
        GROUP_NAME,
        "count_rust_all_messages_4e649a662033c3f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e649a662033c3f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e649a662033c3f7)]
    fn reference_4e649a662033c3f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e649a662033c3f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_56dab8448c534c3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_56DAB8448C534C3C,
        GROUP_NAME,
        "count_rust_http_wiki_freedesktop_org_56dab8448c534c3c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_56dab8448c534c3c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_56dab8448c534c3c)]
    fn rust_56dab8448c534c3c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_56dab8448c534c3c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_56dab8448c534c3c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_56DAB8448C534C3C,
        GROUP_NAME,
        "count_rust_http_wiki_freedesktop_org_56dab8448c534c3c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_56dab8448c534c3c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_56dab8448c534c3c)]
    fn reference_56dab8448c534c3c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_56dab8448c534c3c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5820ebce3bbc3c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5820EBCE3BBC3C81,
        GROUP_NAME,
        "count_rust_fgenesh_exon_5820ebce3bbc3c81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5820ebce3bbc3c81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5820ebce3bbc3c81)]
    fn rust_5820ebce3bbc3c81(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5820ebce3bbc3c81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5820ebce3bbc3c81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5820EBCE3BBC3C81,
        GROUP_NAME,
        "count_rust_fgenesh_exon_5820ebce3bbc3c81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5820ebce3bbc3c81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5820ebce3bbc3c81)]
    fn reference_5820ebce3bbc3c81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5820ebce3bbc3c81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c15299e4d07bd83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C15299E4D07BD83,
        GROUP_NAME,
        "count_rust_amicrosoft_visual_c_6c15299e4d07bd83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c15299e4d07bd83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c15299e4d07bd83)]
    fn rust_6c15299e4d07bd83(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c15299e4d07bd83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c15299e4d07bd83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C15299E4D07BD83,
        GROUP_NAME,
        "count_rust_amicrosoft_visual_c_6c15299e4d07bd83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c15299e4d07bd83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c15299e4d07bd83)]
    fn reference_6c15299e4d07bd83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c15299e4d07bd83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6cfd6f9249992ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6CFD6F9249992ED5,
        GROUP_NAME,
        "count_rust_http_savannah_nongnu_org_6cfd6f9249992ed5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6cfd6f9249992ed5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6cfd6f9249992ed5)]
    fn rust_6cfd6f9249992ed5(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6cfd6f9249992ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6cfd6f9249992ed5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6CFD6F9249992ED5,
        GROUP_NAME,
        "count_rust_http_savannah_nongnu_org_6cfd6f9249992ed5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6cfd6f9249992ed5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6cfd6f9249992ed5)]
    fn reference_6cfd6f9249992ed5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6cfd6f9249992ed5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6fd2b60ad428c9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6FD2B60AD428C9A4,
        GROUP_NAME,
        "count_rust_http_download_savannah_gnu_6fd2b60ad428c9a4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6fd2b60ad428c9a4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6fd2b60ad428c9a4)]
    fn rust_6fd2b60ad428c9a4(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6fd2b60ad428c9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6fd2b60ad428c9a4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6FD2B60AD428C9A4,
        GROUP_NAME,
        "count_rust_http_download_savannah_gnu_6fd2b60ad428c9a4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6fd2b60ad428c9a4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6fd2b60ad428c9a4)]
    fn reference_6fd2b60ad428c9a4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6fd2b60ad428c9a4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8119b432e641986a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8119B432E641986A,
        GROUP_NAME,
        "count_rust_https_mirrors_kernel_org_8119b432e641986a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8119b432e641986a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8119b432e641986a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8119b432e641986a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8119b432e641986a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8119b432e641986a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8119b432e641986a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8119b432e641986a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8119b432e641986a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8119b432e641986a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8119b432e641986a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8119b432e641986a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8119b432e641986a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8119b432e641986a)]
    fn rust_8119b432e641986a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8119b432e641986a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8119b432e641986a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8119B432E641986A,
        GROUP_NAME,
        "count_rust_https_mirrors_kernel_org_8119b432e641986a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8119b432e641986a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8119b432e641986a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8119b432e641986a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8119b432e641986a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8119b432e641986a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8119b432e641986a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8119b432e641986a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8119b432e641986a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8119b432e641986a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8119b432e641986a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8119b432e641986a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8119b432e641986a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8119b432e641986a)]
    fn reference_8119b432e641986a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8119b432e641986a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e4d9e94bbfec81e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E4D9E94BBFEC81E,
        GROUP_NAME,
        "count_rust_http_download_mirror_savanna_8e4d9e94bbfec81e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e4d9e94bbfec81e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e4d9e94bbfec81e)]
    fn rust_8e4d9e94bbfec81e(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e4d9e94bbfec81e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e4d9e94bbfec81e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E4D9E94BBFEC81E,
        GROUP_NAME,
        "count_rust_http_download_mirror_savanna_8e4d9e94bbfec81e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e4d9e94bbfec81e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e4d9e94bbfec81e)]
    fn reference_8e4d9e94bbfec81e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e4d9e94bbfec81e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_930ef6efe43fbb5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_930EF6EFE43FBB5E,
        GROUP_NAME,
        "count_rust_https_mirrors_ocf_berkeley_930ef6efe43fbb5e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_930ef6efe43fbb5e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_930ef6efe43fbb5e)]
    fn rust_930ef6efe43fbb5e(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_930ef6efe43fbb5e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_930ef6efe43fbb5e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_930EF6EFE43FBB5E,
        GROUP_NAME,
        "count_rust_https_mirrors_ocf_berkeley_930ef6efe43fbb5e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_930ef6efe43fbb5e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_930ef6efe43fbb5e)]
    fn reference_930ef6efe43fbb5e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_930ef6efe43fbb5e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_964008b56bd91762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_964008B56BD91762,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_964008b56bd91762"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_964008b56bd91762)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_964008b56bd91762)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_964008b56bd91762)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_964008b56bd91762)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_964008b56bd91762)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_964008b56bd91762)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_964008b56bd91762)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_964008b56bd91762)]
    #[bench::space_run(args = (8usize), setup = setup_rust_964008b56bd91762)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_964008b56bd91762)]
    #[bench::alternating(args = (10usize), setup = setup_rust_964008b56bd91762)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_964008b56bd91762)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_964008b56bd91762)]
    fn rust_964008b56bd91762(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_964008b56bd91762"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_964008b56bd91762(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_964008B56BD91762,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_964008b56bd91762"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_964008b56bd91762)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_964008b56bd91762)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_964008b56bd91762)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_964008b56bd91762)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_964008b56bd91762)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_964008b56bd91762)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_964008b56bd91762)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_964008b56bd91762)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_964008b56bd91762)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_964008b56bd91762)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_964008b56bd91762)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_964008b56bd91762)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_964008b56bd91762)]
    fn reference_964008b56bd91762(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_964008b56bd91762"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9939cdd6d25c6755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9939CDD6D25C6755,
        GROUP_NAME,
        "count_rust_capability_9939cdd6d25c6755"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9939cdd6d25c6755)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9939cdd6d25c6755)]
    fn rust_9939cdd6d25c6755(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9939cdd6d25c6755"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9939cdd6d25c6755(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9939CDD6D25C6755,
        GROUP_NAME,
        "count_rust_capability_9939cdd6d25c6755"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9939cdd6d25c6755)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9939cdd6d25c6755)]
    fn reference_9939cdd6d25c6755(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9939cdd6d25c6755"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ad1c0ee118070541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AD1C0EE118070541,
        GROUP_NAME,
        "count_rust_http_mirrors_ocf_berkeley_ad1c0ee118070541"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ad1c0ee118070541)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ad1c0ee118070541)]
    fn rust_ad1c0ee118070541(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ad1c0ee118070541"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ad1c0ee118070541(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AD1C0EE118070541,
        GROUP_NAME,
        "count_rust_http_mirrors_ocf_berkeley_ad1c0ee118070541"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ad1c0ee118070541)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ad1c0ee118070541)]
    fn reference_ad1c0ee118070541(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ad1c0ee118070541"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_adb54de6eea3fb6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ADB54DE6EEA3FB6C,
        GROUP_NAME,
        "count_rust_http_hackage_haskell_org_adb54de6eea3fb6c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_adb54de6eea3fb6c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_adb54de6eea3fb6c)]
    fn rust_adb54de6eea3fb6c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_adb54de6eea3fb6c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_adb54de6eea3fb6c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ADB54DE6EEA3FB6C,
        GROUP_NAME,
        "count_rust_http_hackage_haskell_org_adb54de6eea3fb6c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_adb54de6eea3fb6c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_adb54de6eea3fb6c)]
    fn reference_adb54de6eea3fb6c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_adb54de6eea3fb6c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae970fef1723dc04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE970FEF1723DC04,
        GROUP_NAME,
        "count_rust_preg_match_ae970fef1723dc04"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae970fef1723dc04)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae970fef1723dc04)]
    fn rust_ae970fef1723dc04(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae970fef1723dc04"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae970fef1723dc04(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE970FEF1723DC04,
        GROUP_NAME,
        "count_rust_preg_match_ae970fef1723dc04"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae970fef1723dc04)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae970fef1723dc04)]
    fn reference_ae970fef1723dc04(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae970fef1723dc04"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b55330a86b5de771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B55330A86B5DE771,
        GROUP_NAME,
        "count_rust_svn_http_b55330a86b5de771"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b55330a86b5de771)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b55330a86b5de771)]
    fn rust_b55330a86b5de771(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b55330a86b5de771"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b55330a86b5de771(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B55330A86B5DE771,
        GROUP_NAME,
        "count_rust_svn_http_b55330a86b5de771"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b55330a86b5de771)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b55330a86b5de771)]
    fn reference_b55330a86b5de771(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b55330a86b5de771"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c09c9db35a9dd391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C09C9DB35A9DD391,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_c09c9db35a9dd391"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c09c9db35a9dd391)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c09c9db35a9dd391)]
    fn rust_c09c9db35a9dd391(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c09c9db35a9dd391"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c09c9db35a9dd391(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C09C9DB35A9DD391,
        GROUP_NAME,
        "count_rust_begin_bps_tagged_block_c09c9db35a9dd391"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c09c9db35a9dd391)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c09c9db35a9dd391)]
    fn reference_c09c9db35a9dd391(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c09c9db35a9dd391"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cb8bf99524e0342f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CB8BF99524E0342F,
        GROUP_NAME,
        "count_rust_ftp_ftp_mirrorservice_org_cb8bf99524e0342f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cb8bf99524e0342f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cb8bf99524e0342f)]
    fn rust_cb8bf99524e0342f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cb8bf99524e0342f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cb8bf99524e0342f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CB8BF99524E0342F,
        GROUP_NAME,
        "count_rust_ftp_ftp_mirrorservice_org_cb8bf99524e0342f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cb8bf99524e0342f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cb8bf99524e0342f)]
    fn reference_cb8bf99524e0342f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cb8bf99524e0342f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f04600da82bfd1eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F04600DA82BFD1EB,
        GROUP_NAME,
        "count_rust_nunhandled_perl_error_caught_f04600da82bfd1eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f04600da82bfd1eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f04600da82bfd1eb)]
    fn rust_f04600da82bfd1eb(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f04600da82bfd1eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f04600da82bfd1eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F04600DA82BFD1EB,
        GROUP_NAME,
        "count_rust_nunhandled_perl_error_caught_f04600da82bfd1eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f04600da82bfd1eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f04600da82bfd1eb)]
    fn reference_f04600da82bfd1eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f04600da82bfd1eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f15ca270707bb44e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F15CA270707BB44E,
        GROUP_NAME,
        "count_rust_ahttps_repo_hex_pm_f15ca270707bb44e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f15ca270707bb44e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f15ca270707bb44e)]
    fn rust_f15ca270707bb44e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f15ca270707bb44e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f15ca270707bb44e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F15CA270707BB44E,
        GROUP_NAME,
        "count_rust_ahttps_repo_hex_pm_f15ca270707bb44e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f15ca270707bb44e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f15ca270707bb44e)]
    fn reference_f15ca270707bb44e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f15ca270707bb44e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ffabb3b11780c67f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FFABB3B11780C67F,
        GROUP_NAME,
        "count_rust_application_xhtml_xml_ffabb3b11780c67f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ffabb3b11780c67f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ffabb3b11780c67f)]
    fn rust_ffabb3b11780c67f(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ffabb3b11780c67f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ffabb3b11780c67f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FFABB3B11780C67F,
        GROUP_NAME,
        "count_rust_application_xhtml_xml_ffabb3b11780c67f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ffabb3b11780c67f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ffabb3b11780c67f)]
    fn reference_ffabb3b11780c67f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ffabb3b11780c67f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_485d68cdf7e4a6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_485D68CDF7E4A6D7,
        GROUP_NAME,
        "count_pcre_namespace_phpstanturbo_485d68cdf7e4a6d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::space_run(args = (8usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::alternating(args = (10usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_485d68cdf7e4a6d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_485d68cdf7e4a6d7)]
    fn native_485d68cdf7e4a6d7(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_485d68cdf7e4a6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_485d68cdf7e4a6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_485D68CDF7E4A6D7,
        GROUP_NAME,
        "count_rust_namespace_phpstanturbo_485d68cdf7e4a6d7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_485d68cdf7e4a6d7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_485d68cdf7e4a6d7)]
    fn rust_485d68cdf7e4a6d7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_485d68cdf7e4a6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_485d68cdf7e4a6d7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_485D68CDF7E4A6D7,
        GROUP_NAME,
        "count_rust_namespace_phpstanturbo_485d68cdf7e4a6d7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_485d68cdf7e4a6d7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_485d68cdf7e4a6d7)]
    fn reference_485d68cdf7e4a6d7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_485d68cdf7e4a6d7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_91e7493960bff399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_91E7493960BFF399,
        GROUP_NAME,
        "count_pcre_try_run_91e7493960bff399"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_91e7493960bff399)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_91e7493960bff399)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_91e7493960bff399)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_91e7493960bff399)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_91e7493960bff399)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_91e7493960bff399)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_91e7493960bff399)]
    #[bench::zero_run(args = (7usize), setup = setup_native_91e7493960bff399)]
    #[bench::space_run(args = (8usize), setup = setup_native_91e7493960bff399)]
    #[bench::newline_run(args = (9usize), setup = setup_native_91e7493960bff399)]
    #[bench::alternating(args = (10usize), setup = setup_native_91e7493960bff399)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_91e7493960bff399)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_91e7493960bff399)]
    fn native_91e7493960bff399(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_91e7493960bff399"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_91e7493960bff399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_91E7493960BFF399,
        GROUP_NAME,
        "count_rust_try_run_91e7493960bff399"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_91e7493960bff399)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_91e7493960bff399)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_91e7493960bff399)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_91e7493960bff399)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_91e7493960bff399)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_91e7493960bff399)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_91e7493960bff399)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_91e7493960bff399)]
    #[bench::space_run(args = (8usize), setup = setup_rust_91e7493960bff399)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_91e7493960bff399)]
    #[bench::alternating(args = (10usize), setup = setup_rust_91e7493960bff399)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_91e7493960bff399)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_91e7493960bff399)]
    fn rust_91e7493960bff399(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_91e7493960bff399"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_91e7493960bff399(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_91E7493960BFF399,
        GROUP_NAME,
        "count_rust_try_run_91e7493960bff399"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_91e7493960bff399)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_91e7493960bff399)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_91e7493960bff399)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_91e7493960bff399)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_91e7493960bff399)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_91e7493960bff399)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_91e7493960bff399)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_91e7493960bff399)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_91e7493960bff399)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_91e7493960bff399)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_91e7493960bff399)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_91e7493960bff399)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_91e7493960bff399)]
    fn reference_91e7493960bff399(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_91e7493960bff399"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b69fa1d176f40088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B69FA1D176F40088,
        GROUP_NAME,
        "count_rust_amicrosoft_edge_webview2_run_b69fa1d176f40088"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b69fa1d176f40088)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b69fa1d176f40088)]
    fn rust_b69fa1d176f40088(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b69fa1d176f40088"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b69fa1d176f40088(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B69FA1D176F40088,
        GROUP_NAME,
        "count_rust_amicrosoft_edge_webview2_run_b69fa1d176f40088"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b69fa1d176f40088)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b69fa1d176f40088)]
    fn reference_b69fa1d176f40088(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b69fa1d176f40088"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ac0fb5d0db7ff7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AC0FB5D0DB7FF7D6,
        GROUP_NAME,
        "count_pcre_s_utc_s_d_ac0fb5d0db7ff7d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::space_run(args = (8usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::alternating(args = (10usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ac0fb5d0db7ff7d6)]
    fn native_ac0fb5d0db7ff7d6(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ac0fb5d0db7ff7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac0fb5d0db7ff7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AC0FB5D0DB7FF7D6,
        GROUP_NAME,
        "count_rust_s_utc_s_d_ac0fb5d0db7ff7d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac0fb5d0db7ff7d6)]
    fn rust_ac0fb5d0db7ff7d6(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac0fb5d0db7ff7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac0fb5d0db7ff7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC0FB5D0DB7FF7D6,
        GROUP_NAME,
        "count_rust_s_utc_s_d_ac0fb5d0db7ff7d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac0fb5d0db7ff7d6)]
    fn reference_ac0fb5d0db7ff7d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac0fb5d0db7ff7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_12c193a98ea117a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_12C193A98EA117A9, GROUP_NAME, "count_rust_beval_12c193a98ea117a9")]
    #[bench::empty(args = (0usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_12c193a98ea117a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_12c193a98ea117a9)]
    fn rust_12c193a98ea117a9(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_12c193a98ea117a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_12c193a98ea117a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_12C193A98EA117A9,
        GROUP_NAME,
        "count_rust_beval_12c193a98ea117a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_12c193a98ea117a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_12c193a98ea117a9)]
    fn reference_12c193a98ea117a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_12c193a98ea117a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a6f126c383bbc45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1A6F126C383BBC45, GROUP_NAME, "count_rust_beval_1a6f126c383bbc45")]
    #[bench::empty(args = (0usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a6f126c383bbc45)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a6f126c383bbc45)]
    fn rust_1a6f126c383bbc45(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a6f126c383bbc45"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a6f126c383bbc45(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A6F126C383BBC45,
        GROUP_NAME,
        "count_rust_beval_1a6f126c383bbc45"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a6f126c383bbc45)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a6f126c383bbc45)]
    fn reference_1a6f126c383bbc45(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a6f126c383bbc45"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b1d55f6e72dd2930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B1D55F6E72DD2930,
        GROUP_NAME,
        "count_pcre_espn_app_b1d55f6e72dd2930"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::space_run(args = (8usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::alternating(args = (10usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b1d55f6e72dd2930)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b1d55f6e72dd2930)]
    fn native_b1d55f6e72dd2930(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b1d55f6e72dd2930"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1d55f6e72dd2930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1D55F6E72DD2930,
        GROUP_NAME,
        "count_rust_espn_app_b1d55f6e72dd2930"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1d55f6e72dd2930)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1d55f6e72dd2930)]
    fn rust_b1d55f6e72dd2930(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1d55f6e72dd2930"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1d55f6e72dd2930(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1D55F6E72DD2930,
        GROUP_NAME,
        "count_rust_espn_app_b1d55f6e72dd2930"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1d55f6e72dd2930)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1d55f6e72dd2930)]
    fn reference_b1d55f6e72dd2930(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1d55f6e72dd2930"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c0a9c528e1472985(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C0A9C528E1472985,
        GROUP_NAME,
        "count_pcre_format_c0a9c528e1472985"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::space_run(args = (8usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::alternating(args = (10usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c0a9c528e1472985)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c0a9c528e1472985)]
    fn native_c0a9c528e1472985(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c0a9c528e1472985"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c0a9c528e1472985(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C0A9C528E1472985,
        GROUP_NAME,
        "count_rust_format_c0a9c528e1472985"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c0a9c528e1472985)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c0a9c528e1472985)]
    fn rust_c0a9c528e1472985(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c0a9c528e1472985"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c0a9c528e1472985(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C0A9C528E1472985,
        GROUP_NAME,
        "count_rust_format_c0a9c528e1472985"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c0a9c528e1472985)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c0a9c528e1472985)]
    fn reference_c0a9c528e1472985(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c0a9c528e1472985"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7bad5d32abbb3d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7BAD5D32ABBB3D9,
        GROUP_NAME,
        "count_rust_pattern_d7bad5d32abbb3d9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7bad5d32abbb3d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7bad5d32abbb3d9)]
    fn rust_d7bad5d32abbb3d9(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7bad5d32abbb3d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7bad5d32abbb3d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7BAD5D32ABBB3D9,
        GROUP_NAME,
        "count_rust_pattern_d7bad5d32abbb3d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7bad5d32abbb3d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7bad5d32abbb3d9)]
    fn reference_d7bad5d32abbb3d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7bad5d32abbb3d9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_492065b04488553a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_492065B04488553A,
        GROUP_NAME,
        "count_rust_a_version_z_492065b04488553a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_492065b04488553a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_492065b04488553a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_492065b04488553a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_492065b04488553a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_492065b04488553a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_492065b04488553a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_492065b04488553a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_492065b04488553a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_492065b04488553a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_492065b04488553a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_492065b04488553a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_492065b04488553a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_492065b04488553a)]
    fn rust_492065b04488553a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_492065b04488553a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_492065b04488553a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_492065B04488553A,
        GROUP_NAME,
        "count_rust_a_version_z_492065b04488553a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_492065b04488553a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_492065b04488553a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_492065b04488553a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_492065b04488553a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_492065b04488553a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_492065b04488553a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_492065b04488553a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_492065b04488553a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_492065b04488553a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_492065b04488553a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_492065b04488553a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_492065b04488553a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_492065b04488553a)]
    fn reference_492065b04488553a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_492065b04488553a"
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
                criterion::BenchmarkId::new(RUST_22BE2CE5AFD1233C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_22be2ce5afd1233c(regime);
                    bencher.iter(|| rust_22be2ce5afd1233c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_22BE2CE5AFD1233C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_22be2ce5afd1233c(regime);
                    bencher.iter(|| reference_22be2ce5afd1233c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44E1403D56B2EE90.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44e1403d56b2ee90(regime);
                    bencher.iter(|| rust_44e1403d56b2ee90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44E1403D56B2EE90.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44e1403d56b2ee90(regime);
                    bencher.iter(|| reference_44e1403d56b2ee90(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E649A662033C3F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e649a662033c3f7(regime);
                    bencher.iter(|| rust_4e649a662033c3f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E649A662033C3F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e649a662033c3f7(regime);
                    bencher.iter(|| reference_4e649a662033c3f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_56DAB8448C534C3C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_56dab8448c534c3c(regime);
                    bencher.iter(|| rust_56dab8448c534c3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_56DAB8448C534C3C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_56dab8448c534c3c(regime);
                    bencher.iter(|| reference_56dab8448c534c3c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5820EBCE3BBC3C81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5820ebce3bbc3c81(regime);
                    bencher.iter(|| rust_5820ebce3bbc3c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5820EBCE3BBC3C81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5820ebce3bbc3c81(regime);
                    bencher.iter(|| reference_5820ebce3bbc3c81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C15299E4D07BD83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c15299e4d07bd83(regime);
                    bencher.iter(|| rust_6c15299e4d07bd83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C15299E4D07BD83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c15299e4d07bd83(regime);
                    bencher.iter(|| reference_6c15299e4d07bd83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6CFD6F9249992ED5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6cfd6f9249992ed5(regime);
                    bencher.iter(|| rust_6cfd6f9249992ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6CFD6F9249992ED5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6cfd6f9249992ed5(regime);
                    bencher.iter(|| reference_6cfd6f9249992ed5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6FD2B60AD428C9A4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6fd2b60ad428c9a4(regime);
                    bencher.iter(|| rust_6fd2b60ad428c9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6FD2B60AD428C9A4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6fd2b60ad428c9a4(regime);
                    bencher.iter(|| reference_6fd2b60ad428c9a4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8119B432E641986A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8119b432e641986a(regime);
                    bencher.iter(|| rust_8119b432e641986a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8119B432E641986A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8119b432e641986a(regime);
                    bencher.iter(|| reference_8119b432e641986a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E4D9E94BBFEC81E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e4d9e94bbfec81e(regime);
                    bencher.iter(|| rust_8e4d9e94bbfec81e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E4D9E94BBFEC81E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e4d9e94bbfec81e(regime);
                    bencher.iter(|| reference_8e4d9e94bbfec81e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_930EF6EFE43FBB5E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_930ef6efe43fbb5e(regime);
                    bencher.iter(|| rust_930ef6efe43fbb5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_930EF6EFE43FBB5E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_930ef6efe43fbb5e(regime);
                    bencher.iter(|| reference_930ef6efe43fbb5e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_964008B56BD91762.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_964008b56bd91762(regime);
                    bencher.iter(|| rust_964008b56bd91762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_964008B56BD91762.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_964008b56bd91762(regime);
                    bencher.iter(|| reference_964008b56bd91762(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9939CDD6D25C6755.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9939cdd6d25c6755(regime);
                    bencher.iter(|| rust_9939cdd6d25c6755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9939CDD6D25C6755.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9939cdd6d25c6755(regime);
                    bencher.iter(|| reference_9939cdd6d25c6755(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AD1C0EE118070541.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ad1c0ee118070541(regime);
                    bencher.iter(|| rust_ad1c0ee118070541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AD1C0EE118070541.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ad1c0ee118070541(regime);
                    bencher.iter(|| reference_ad1c0ee118070541(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ADB54DE6EEA3FB6C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_adb54de6eea3fb6c(regime);
                    bencher.iter(|| rust_adb54de6eea3fb6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ADB54DE6EEA3FB6C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_adb54de6eea3fb6c(regime);
                    bencher.iter(|| reference_adb54de6eea3fb6c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE970FEF1723DC04.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae970fef1723dc04(regime);
                    bencher.iter(|| rust_ae970fef1723dc04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE970FEF1723DC04.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae970fef1723dc04(regime);
                    bencher.iter(|| reference_ae970fef1723dc04(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B55330A86B5DE771.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b55330a86b5de771(regime);
                    bencher.iter(|| rust_b55330a86b5de771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B55330A86B5DE771.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b55330a86b5de771(regime);
                    bencher.iter(|| reference_b55330a86b5de771(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C09C9DB35A9DD391.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c09c9db35a9dd391(regime);
                    bencher.iter(|| rust_c09c9db35a9dd391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C09C9DB35A9DD391.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c09c9db35a9dd391(regime);
                    bencher.iter(|| reference_c09c9db35a9dd391(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CB8BF99524E0342F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cb8bf99524e0342f(regime);
                    bencher.iter(|| rust_cb8bf99524e0342f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CB8BF99524E0342F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cb8bf99524e0342f(regime);
                    bencher.iter(|| reference_cb8bf99524e0342f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F04600DA82BFD1EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f04600da82bfd1eb(regime);
                    bencher.iter(|| rust_f04600da82bfd1eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F04600DA82BFD1EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f04600da82bfd1eb(regime);
                    bencher.iter(|| reference_f04600da82bfd1eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F15CA270707BB44E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f15ca270707bb44e(regime);
                    bencher.iter(|| rust_f15ca270707bb44e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F15CA270707BB44E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f15ca270707bb44e(regime);
                    bencher.iter(|| reference_f15ca270707bb44e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FFABB3B11780C67F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ffabb3b11780c67f(regime);
                    bencher.iter(|| rust_ffabb3b11780c67f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FFABB3B11780C67F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ffabb3b11780c67f(regime);
                    bencher.iter(|| reference_ffabb3b11780c67f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_485D68CDF7E4A6D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_485d68cdf7e4a6d7(regime);
                    bencher.iter(|| native_485d68cdf7e4a6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_485D68CDF7E4A6D7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_485d68cdf7e4a6d7(regime);
                    bencher.iter(|| rust_485d68cdf7e4a6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_485D68CDF7E4A6D7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_485d68cdf7e4a6d7(regime);
                    bencher.iter(|| reference_485d68cdf7e4a6d7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_91E7493960BFF399.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_91e7493960bff399(regime);
                    bencher.iter(|| native_91e7493960bff399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_91E7493960BFF399.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_91e7493960bff399(regime);
                    bencher.iter(|| rust_91e7493960bff399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_91E7493960BFF399.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_91e7493960bff399(regime);
                    bencher.iter(|| reference_91e7493960bff399(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B69FA1D176F40088.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b69fa1d176f40088(regime);
                    bencher.iter(|| rust_b69fa1d176f40088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B69FA1D176F40088.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b69fa1d176f40088(regime);
                    bencher.iter(|| reference_b69fa1d176f40088(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AC0FB5D0DB7FF7D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ac0fb5d0db7ff7d6(regime);
                    bencher.iter(|| native_ac0fb5d0db7ff7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC0FB5D0DB7FF7D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac0fb5d0db7ff7d6(regime);
                    bencher.iter(|| rust_ac0fb5d0db7ff7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC0FB5D0DB7FF7D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac0fb5d0db7ff7d6(regime);
                    bencher.iter(|| reference_ac0fb5d0db7ff7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_12C193A98EA117A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_12c193a98ea117a9(regime);
                    bencher.iter(|| rust_12c193a98ea117a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_12C193A98EA117A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_12c193a98ea117a9(regime);
                    bencher.iter(|| reference_12c193a98ea117a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A6F126C383BBC45.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a6f126c383bbc45(regime);
                    bencher.iter(|| rust_1a6f126c383bbc45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A6F126C383BBC45.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a6f126c383bbc45(regime);
                    bencher.iter(|| reference_1a6f126c383bbc45(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B1D55F6E72DD2930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b1d55f6e72dd2930(regime);
                    bencher.iter(|| native_b1d55f6e72dd2930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1D55F6E72DD2930.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1d55f6e72dd2930(regime);
                    bencher.iter(|| rust_b1d55f6e72dd2930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1D55F6E72DD2930.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1d55f6e72dd2930(regime);
                    bencher.iter(|| reference_b1d55f6e72dd2930(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C0A9C528E1472985.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c0a9c528e1472985(regime);
                    bencher.iter(|| native_c0a9c528e1472985(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C0A9C528E1472985.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c0a9c528e1472985(regime);
                    bencher.iter(|| rust_c0a9c528e1472985(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C0A9C528E1472985.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c0a9c528e1472985(regime);
                    bencher.iter(|| reference_c0a9c528e1472985(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7BAD5D32ABBB3D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7bad5d32abbb3d9(regime);
                    bencher.iter(|| rust_d7bad5d32abbb3d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7BAD5D32ABBB3D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7bad5d32abbb3d9(regime);
                    bencher.iter(|| reference_d7bad5d32abbb3d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_492065B04488553A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_492065b04488553a(regime);
                    bencher.iter(|| rust_492065b04488553a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_492065B04488553A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_492065b04488553a(regime);
                    bencher.iter(|| reference_492065b04488553a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_22BE2CE5AFD1233C , REFERENCE_22BE2CE5AFD1233C , RUST_44E1403D56B2EE90 , REFERENCE_44E1403D56B2EE90 , RUST_4E649A662033C3F7 , REFERENCE_4E649A662033C3F7 , RUST_56DAB8448C534C3C , REFERENCE_56DAB8448C534C3C , RUST_5820EBCE3BBC3C81 , REFERENCE_5820EBCE3BBC3C81 , RUST_6C15299E4D07BD83 , REFERENCE_6C15299E4D07BD83 , RUST_6CFD6F9249992ED5 , REFERENCE_6CFD6F9249992ED5 , RUST_6FD2B60AD428C9A4 , REFERENCE_6FD2B60AD428C9A4 , RUST_8119B432E641986A , REFERENCE_8119B432E641986A , RUST_8E4D9E94BBFEC81E , REFERENCE_8E4D9E94BBFEC81E , RUST_930EF6EFE43FBB5E , REFERENCE_930EF6EFE43FBB5E , RUST_964008B56BD91762 , REFERENCE_964008B56BD91762 , RUST_9939CDD6D25C6755 , REFERENCE_9939CDD6D25C6755 , RUST_AD1C0EE118070541 , REFERENCE_AD1C0EE118070541 , RUST_ADB54DE6EEA3FB6C , REFERENCE_ADB54DE6EEA3FB6C , RUST_AE970FEF1723DC04 , REFERENCE_AE970FEF1723DC04 , RUST_B55330A86B5DE771 , REFERENCE_B55330A86B5DE771 , RUST_C09C9DB35A9DD391 , REFERENCE_C09C9DB35A9DD391 , RUST_CB8BF99524E0342F , REFERENCE_CB8BF99524E0342F , RUST_F04600DA82BFD1EB , REFERENCE_F04600DA82BFD1EB , RUST_F15CA270707BB44E , REFERENCE_F15CA270707BB44E , RUST_FFABB3B11780C67F , REFERENCE_FFABB3B11780C67F , NATIVE_485D68CDF7E4A6D7 , RUST_485D68CDF7E4A6D7 , REFERENCE_485D68CDF7E4A6D7 , NATIVE_91E7493960BFF399 , RUST_91E7493960BFF399 , REFERENCE_91E7493960BFF399 , RUST_B69FA1D176F40088 , REFERENCE_B69FA1D176F40088 , NATIVE_AC0FB5D0DB7FF7D6 , RUST_AC0FB5D0DB7FF7D6 , REFERENCE_AC0FB5D0DB7FF7D6 , RUST_12C193A98EA117A9 , REFERENCE_12C193A98EA117A9 , RUST_1A6F126C383BBC45 , REFERENCE_1A6F126C383BBC45 , NATIVE_B1D55F6E72DD2930 , RUST_B1D55F6E72DD2930 , REFERENCE_B1D55F6E72DD2930 , NATIVE_C0A9C528E1472985 , RUST_C0A9C528E1472985 , REFERENCE_C0A9C528E1472985 , RUST_D7BAD5D32ABBB3D9 , REFERENCE_D7BAD5D32ABBB3D9 , RUST_492065B04488553A , REFERENCE_492065B04488553A] , } , } ,);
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
