//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_023";
regexity::regex!(
    Native0,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\(.{0,30}; ?([a-zA-Z]+) ?;.{0,30}(201[1-9]).{0,30}\\)",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "HbbTV/\\d+\\.\\d+\\.\\d+ \\(.{0,30}; ?([a-zA-Z]+) ?;.{0,30}(201[1-9]).{0,30}\\)",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "<base\\s+href=['\"]*([^'\"]+)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "<base\\s+href=['\"]*([^'\"]+)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\[[^\\]]+\\]\\s*", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\[[^\\]]+\\]\\s*", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, " Symbol \\s+ kind\\. \\s", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, " Symbol \\s+ kind\\. \\s", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, " yacc\\.c : \\d+ \\s", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, " yacc\\.c : \\d+ \\s", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, " no \\s+ critic \\s", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, " no \\s+ critic \\s", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "or\\s+mysql_version_eq\\(\\s", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "or\\s+mysql_version_eq\\(\\s", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "--------+\\r?\\n.+?(\\d+)\\r?\\n.+?(\\d+)\\r?\\n",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "--------+\\r?\\n.+?(\\d+)\\r?\\n.+?(\\d+)\\r?\\n",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "assets\\/[a-z]{1,12}.datPK", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "assets\\/[a-z]{1,12}.datPK", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "%s\\\\windows10-kb[0-9]{7}.exe", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "%s\\\\windows10-kb[0-9]{7}.exe", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "App_Web_[a-zA-Z0-9]{7,8}.dll", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "App_Web_[a-zA-Z0-9]{7,8}.dll", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "RunProgram=\\\"hidcon:[a-zA-Z0-9]{1,16}.cmd",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "RunProgram=\\\"hidcon:[a-zA-Z0-9]{1,16}.cmd",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "\\$[a-z]{4} = \\$[a-z]{4}\\(\"[a-z][a-z]?\",[\\s]?\"\",[\\s]?\"",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "\\$[a-z]{4} = \\$[a-z]{4}\\(\"[a-z][a-z]?\",[\\s]?\"\",[\\s]?\"",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "InettvBrowser/[0-9]{1,30}\\.[0-9A-Z]{1,30} \\([^;]{0,200};([^;]{0,200});[^;]{0,200};[^\\)]{0,10}\\)",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "InettvBrowser/[0-9]{1,30}\\.[0-9A-Z]{1,30} \\([^;]{0,200};([^;]{0,200});[^;]{0,200};[^\\)]{0,10}\\)",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "InettvBrowser/[0-9]{1,30}\\.[0-9A-Z]{1,30} \\([^;]{0,200};(Sony)([^;]{0,200});[^;]{0,200};[^\\)]{0,10}\\)",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "InettvBrowser/[0-9]{1,30}\\.[0-9A-Z]{1,30} \\([^;]{0,200};(Sony)([^;]{0,200});[^;]{0,200};[^\\)]{0,10}\\)",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "my[\\x09\\x20]{1,32}\\$\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}fork\\([\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};\\s{1,128}if[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}\\$\\w{1,64}[\\x09\\x20]{0,32}==[\\x09\\x20]{0,32}0[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32}\\{\\s{1,128}exec\\(",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "my[\\x09\\x20]{1,32}\\$\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}fork\\([\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};\\s{1,128}if[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}\\$\\w{1,64}[\\x09\\x20]{0,32}==[\\x09\\x20]{0,32}0[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32}\\{\\s{1,128}exec\\(",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "Mozilla.{1,200}(DuckDuckGo)/(\\d+)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "Mozilla.{1,200}(DuckDuckGo)/(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Chrome/.{1,200}( MMS)/(\\d+).(\\d+).(\\d+)",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "Chrome/.{1,200}( MMS)/(\\d+).(\\d+).(\\d+)",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "(?:Chrome).{1,300}(OPR)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "(?:Chrome).{1,300}(OPR)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?:Mobile Safari).{1,300}(OPR)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "(?:Mobile Safari).{1,300}(OPR)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    " Mobile .{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    " Mobile .{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "Version/.{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "Version/.{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "; wv\\).{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "; wv\\).{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\\\x[\\dA-Fa-f]{2}", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\\\x[\\dA-Fa-f]{2}", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "\\x50\\x4B\\x01\\x02[\\x00-\\xff]{32}[A-Za-z0-9+\\/]{6}",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "\\x50\\x4B\\x01\\x02[\\x00-\\xff]{32}[A-Za-z0-9+\\/]{6}",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "<<\\/Names\\[\\([\\w]{1,12}.docm\\)",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "<<\\/Names\\[\\([\\w]{1,12}.docm\\)",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "Android Application[^\\-]{1,300} - ([^ ]+) (.{1,200}) \\w{1,20} - ",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "Android Application[^\\-]{1,300} - ([^ ]+) (.{1,200}) \\w{1,20} - ",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "Android [^;]{1,200}; ([^ ]+) (Sony)/",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "Android [^;]{1,200}; ([^ ]+) (Sony)/",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(
    Native28,
    "AppleWebKit.{1,200} (NX)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Pcre
);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(
    Rust28,
    "AppleWebKit.{1,200} (NX)/(\\d+)\\.(\\d+)\\.(\\d+)",
    dialect = Rust
);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "';\\$\\w{1,2}='", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "';\\$\\w{1,2}='", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "widgetConfig.{1,6}code", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "widgetConfig.{1,6}code", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "autodiscover\\/autodiscover\\.json[^\\n]{1,60}&X-Rps-CAT=",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "autodiscover\\/autodiscover\\.json[^\\n]{1,60}&X-Rps-CAT=",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 4888usize,
        id: "32fb01abb59b6456",
        pattern: "HbbTV/\\d+\\.\\d+\\.\\d+ \\(.{0,30}; ?([a-zA-Z]+) ?;.{0,30}(201[1-9]).{0,30}\\)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4369usize,
        id: "4baa73002b055b88",
        pattern: "<base\\s+href=['\"]*([^'\"]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 7411usize,
        id: "be0240a4c82fd3ee",
        pattern: "\\[[^\\]]+\\]\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_imap_generic.php",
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
        index: 149usize,
        id: "26c4ee2a818e4b5c",
        pattern: " Symbol \\s+ kind\\. \\s",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 249usize,
        id: "9f51a4c063a95ec6",
        pattern: " yacc\\.c : \\d+ \\s",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/regen_perly.pl",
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
        index: 241usize,
        id: "cd3ee9876c9f4f97",
        pattern: " no \\s+ critic \\s",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Annotation.pm",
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
        index: 13613usize,
        id: "d7d663678650cc6b",
        pattern: "or\\s+mysql_version_eq\\(\\s",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/lts_autobump.pl",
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
        index: 3329usize,
        id: "b68b36e44b1520ed",
        pattern: "--------+\\r?\\n.+?(\\d+)\\r?\\n.+?(\\d+)\\r?\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Console/Terminal.php",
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
        index: 13083usize,
        id: "39e0d4d1956858c5",
        pattern: "assets\\/[a-z]{1,12}.datPK",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/deprecated/Android/Android_Marcher_2.yar",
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
        index: 416usize,
        id: "3b61b23b110e6ad4",
        pattern: "%s\\\\windows10-kb[0-9]{7}.exe",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_lazarus_jun18.yar",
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
        index: 4627usize,
        id: "e451d5855a334589",
        pattern: "App_Web_[a-zA-Z0-9]{7,8}.dll",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium.yar",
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
        index: 5123usize,
        id: "f2ec85190d088f52",
        pattern: "RunProgram=\\\"hidcon:[a-zA-Z0-9]{1,16}.cmd",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_suspicious_strings.yar",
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
        index: 6286usize,
        id: "5dbbe33e3f4d0931",
        pattern: "\\$[a-z]{4} = \\$[a-z]{4}\\(\"[a-z][a-z]?\",[\\s]?\"\",[\\s]?\"",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_THOR_Webshells.yar",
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
        index: 4915usize,
        id: "db512f61dec47a1c",
        pattern: "InettvBrowser/[0-9]{1,30}\\.[0-9A-Z]{1,30} \\([^;]{0,200};([^;]{0,200});[^;]{0,200};[^\\)]{0,10}\\)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4914usize,
        id: "0189f11f5a55b926",
        pattern: "InettvBrowser/[0-9]{1,30}\\.[0-9A-Z]{1,30} \\([^;]{0,200};(Sony)([^;]{0,200});[^;]{0,200};[^\\)]{0,10}\\)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 13568usize,
        id: "11bf7e17514296f9",
        pattern: "my[\\x09\\x20]{1,32}\\$\\w{1,64}[\\x09\\x20]{0,32}=[\\x09\\x20]{0,32}fork\\([\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32};\\s{1,128}if[\\x09\\x20]{0,32}\\([\\x09\\x20]{0,32}\\$\\w{1,64}[\\x09\\x20]{0,32}==[\\x09\\x20]{0,32}0[\\x09\\x20]{0,32}\\)[\\x09\\x20]{0,32}\\{\\s{1,128}exec\\(",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_pulsesecure.yar",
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
        index: 4991usize,
        id: "c99edda390c50782",
        pattern: "Mozilla.{1,200}(DuckDuckGo)/(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4771usize,
        id: "f372a918c8e99452",
        pattern: "Chrome/.{1,200}( MMS)/(\\d+).(\\d+).(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 902usize,
        id: "2931e5d2e9dca366",
        pattern: "(?:Chrome).{1,300}(OPR)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 914usize,
        id: "b6733a416851e832",
        pattern: "(?:Mobile Safari).{1,300}(OPR)/(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 147usize,
        id: "760296ffe4480283",
        pattern: " Mobile .{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5233usize,
        id: "c4cde57887899e8a",
        pattern: "Version/.{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 3778usize,
        id: "e67c4f7a1c97966a",
        pattern: "; wv\\).{1,300}(Chrome)/(\\d+)\\.(\\d+)\\.(\\d+)\\.(\\d+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 7551usize,
        id: "e017ffce47ed93a1",
        pattern: "\\\\x[\\dA-Fa-f]{2}",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/ValuesAndExpressions/ProhibitEscapedCharacters.pm",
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
        index: 8418usize,
        id: "b1094c50a64179fd",
        pattern: "\\x50\\x4B\\x01\\x02[\\x00-\\xff]{32}[A-Za-z0-9+\\/]{6}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/deprecated/Android/Android_Finspy.yar",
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
        index: 4288usize,
        id: "a5f3fb7f709c3378",
        pattern: "<<\\/Names\\[\\([\\w]{1,12}.docm\\)",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/general_officemacros.yar",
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
        index: 4608usize,
        id: "e0818eae17ac1c6f",
        pattern: "Android Application[^\\-]{1,300} - ([^ ]+) (.{1,200}) \\w{1,20} - ",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4610usize,
        id: "44865d5e215d457e",
        pattern: "Android [^;]{1,200}; ([^ ]+) (Sony)/",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4629usize,
        id: "ca83952c737b6804",
        pattern: "AppleWebKit.{1,200} (NX)/(\\d+)\\.(\\d+)\\.(\\d+)",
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
        index: 476usize,
        id: "04bf8280d87e787f",
        pattern: "';\\$\\w{1,2}='",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_webshells.yar",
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
        index: 13908usize,
        id: "1a7f985fa4091aa1",
        pattern: "widgetConfig.{1,6}code",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/vBulletin_5.x_rce/vbulletin_5.x_rce.rules",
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
        index: 13093usize,
        id: "477baf4d49a75165",
        pattern: "autodiscover\\/autodiscover\\.json[^\\n]{1,60}&X-Rps-CAT=",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_proxyshell.yar",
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
    fn setup_native_32fb01abb59b6456(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_32FB01ABB59B6456,
        GROUP_NAME,
        "count_pcre_hbbtv_d_d_d_32fb01abb59b6456"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::zero_run(args = (7usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::space_run(args = (8usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::newline_run(args = (9usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::alternating(args = (10usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_32fb01abb59b6456)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_32fb01abb59b6456)]
    fn native_32fb01abb59b6456(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_32fb01abb59b6456"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32fb01abb59b6456(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32FB01ABB59B6456,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_32fb01abb59b6456"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32fb01abb59b6456)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32fb01abb59b6456)]
    fn rust_32fb01abb59b6456(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32fb01abb59b6456"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32fb01abb59b6456(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32FB01ABB59B6456,
        GROUP_NAME,
        "count_rust_hbbtv_d_d_d_32fb01abb59b6456"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32fb01abb59b6456)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32fb01abb59b6456)]
    fn reference_32fb01abb59b6456(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32fb01abb59b6456"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4baa73002b055b88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4BAA73002B055B88,
        GROUP_NAME,
        "count_rust_base_s_href_4baa73002b055b88"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4baa73002b055b88)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4baa73002b055b88)]
    fn rust_4baa73002b055b88(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4baa73002b055b88"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4baa73002b055b88(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4BAA73002B055B88,
        GROUP_NAME,
        "count_rust_base_s_href_4baa73002b055b88"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4baa73002b055b88)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4baa73002b055b88)]
    fn reference_4baa73002b055b88(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4baa73002b055b88"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be0240a4c82fd3ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE0240A4C82FD3EE, GROUP_NAME, "count_rust_s_be0240a4c82fd3ee")]
    #[bench::empty(args = (0usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be0240a4c82fd3ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be0240a4c82fd3ee)]
    fn rust_be0240a4c82fd3ee(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be0240a4c82fd3ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be0240a4c82fd3ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE0240A4C82FD3EE,
        GROUP_NAME,
        "count_rust_s_be0240a4c82fd3ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be0240a4c82fd3ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be0240a4c82fd3ee)]
    fn reference_be0240a4c82fd3ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be0240a4c82fd3ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26c4ee2a818e4b5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26C4EE2A818E4B5C,
        GROUP_NAME,
        "count_rust_symbol_s_kind_s_26c4ee2a818e4b5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26c4ee2a818e4b5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26c4ee2a818e4b5c)]
    fn rust_26c4ee2a818e4b5c(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26c4ee2a818e4b5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26c4ee2a818e4b5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26C4EE2A818E4B5C,
        GROUP_NAME,
        "count_rust_symbol_s_kind_s_26c4ee2a818e4b5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26c4ee2a818e4b5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26c4ee2a818e4b5c)]
    fn reference_26c4ee2a818e4b5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26c4ee2a818e4b5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9f51a4c063a95ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9F51A4C063A95EC6,
        GROUP_NAME,
        "count_rust_yacc_c_d_s_9f51a4c063a95ec6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9f51a4c063a95ec6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9f51a4c063a95ec6)]
    fn rust_9f51a4c063a95ec6(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9f51a4c063a95ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9f51a4c063a95ec6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9F51A4C063A95EC6,
        GROUP_NAME,
        "count_rust_yacc_c_d_s_9f51a4c063a95ec6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9f51a4c063a95ec6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9f51a4c063a95ec6)]
    fn reference_9f51a4c063a95ec6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9f51a4c063a95ec6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cd3ee9876c9f4f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CD3EE9876C9F4F97,
        GROUP_NAME,
        "count_rust_no_s_critic_s_cd3ee9876c9f4f97"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cd3ee9876c9f4f97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cd3ee9876c9f4f97)]
    fn rust_cd3ee9876c9f4f97(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cd3ee9876c9f4f97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cd3ee9876c9f4f97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CD3EE9876C9F4F97,
        GROUP_NAME,
        "count_rust_no_s_critic_s_cd3ee9876c9f4f97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cd3ee9876c9f4f97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cd3ee9876c9f4f97)]
    fn reference_cd3ee9876c9f4f97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cd3ee9876c9f4f97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d7d663678650cc6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D7D663678650CC6B,
        GROUP_NAME,
        "count_rust_or_s_mysql_version_d7d663678650cc6b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d7d663678650cc6b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d7d663678650cc6b)]
    fn rust_d7d663678650cc6b(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d7d663678650cc6b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d7d663678650cc6b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D7D663678650CC6B,
        GROUP_NAME,
        "count_rust_or_s_mysql_version_d7d663678650cc6b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d7d663678650cc6b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d7d663678650cc6b)]
    fn reference_d7d663678650cc6b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d7d663678650cc6b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b68b36e44b1520ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B68B36E44B1520ED,
        GROUP_NAME,
        "count_pcre_r_n_d_r_b68b36e44b1520ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::space_run(args = (8usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::alternating(args = (10usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b68b36e44b1520ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b68b36e44b1520ed)]
    fn native_b68b36e44b1520ed(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b68b36e44b1520ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b68b36e44b1520ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B68B36E44B1520ED,
        GROUP_NAME,
        "count_rust_r_n_d_r_b68b36e44b1520ed"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b68b36e44b1520ed)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b68b36e44b1520ed)]
    fn rust_b68b36e44b1520ed(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b68b36e44b1520ed"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b68b36e44b1520ed(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B68B36E44B1520ED,
        GROUP_NAME,
        "count_rust_r_n_d_r_b68b36e44b1520ed"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b68b36e44b1520ed)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b68b36e44b1520ed)]
    fn reference_b68b36e44b1520ed(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b68b36e44b1520ed"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_39e0d4d1956858c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_39E0D4D1956858C5,
        GROUP_NAME,
        "count_rust_assets_a_z_1_39e0d4d1956858c5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_39e0d4d1956858c5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_39e0d4d1956858c5)]
    fn rust_39e0d4d1956858c5(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_39e0d4d1956858c5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_39e0d4d1956858c5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_39E0D4D1956858C5,
        GROUP_NAME,
        "count_rust_assets_a_z_1_39e0d4d1956858c5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_39e0d4d1956858c5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_39e0d4d1956858c5)]
    fn reference_39e0d4d1956858c5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_39e0d4d1956858c5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3b61b23b110e6ad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3B61B23B110E6AD4,
        GROUP_NAME,
        "count_rust_s_windows10_kb_0_3b61b23b110e6ad4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3b61b23b110e6ad4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3b61b23b110e6ad4)]
    fn rust_3b61b23b110e6ad4(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3b61b23b110e6ad4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3b61b23b110e6ad4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3B61B23B110E6AD4,
        GROUP_NAME,
        "count_rust_s_windows10_kb_0_3b61b23b110e6ad4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3b61b23b110e6ad4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3b61b23b110e6ad4)]
    fn reference_3b61b23b110e6ad4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3b61b23b110e6ad4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e451d5855a334589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E451D5855A334589,
        GROUP_NAME,
        "count_rust_app_web_a_za_e451d5855a334589"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e451d5855a334589)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e451d5855a334589)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e451d5855a334589)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e451d5855a334589)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e451d5855a334589)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e451d5855a334589)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e451d5855a334589)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e451d5855a334589)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e451d5855a334589)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e451d5855a334589)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e451d5855a334589)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e451d5855a334589)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e451d5855a334589)]
    fn rust_e451d5855a334589(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e451d5855a334589"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e451d5855a334589(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E451D5855A334589,
        GROUP_NAME,
        "count_rust_app_web_a_za_e451d5855a334589"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e451d5855a334589)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e451d5855a334589)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e451d5855a334589)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e451d5855a334589)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e451d5855a334589)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e451d5855a334589)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e451d5855a334589)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e451d5855a334589)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e451d5855a334589)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e451d5855a334589)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e451d5855a334589)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e451d5855a334589)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e451d5855a334589)]
    fn reference_e451d5855a334589(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e451d5855a334589"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f2ec85190d088f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F2EC85190D088F52,
        GROUP_NAME,
        "count_rust_runprogram_hidcon_a_za_f2ec85190d088f52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f2ec85190d088f52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f2ec85190d088f52)]
    fn rust_f2ec85190d088f52(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f2ec85190d088f52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f2ec85190d088f52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F2EC85190D088F52,
        GROUP_NAME,
        "count_rust_runprogram_hidcon_a_za_f2ec85190d088f52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f2ec85190d088f52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f2ec85190d088f52)]
    fn reference_f2ec85190d088f52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f2ec85190d088f52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5dbbe33e3f4d0931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DBBE33E3F4D0931,
        GROUP_NAME,
        "count_rust_a_z_4_a_5dbbe33e3f4d0931"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5dbbe33e3f4d0931)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5dbbe33e3f4d0931)]
    fn rust_5dbbe33e3f4d0931(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5dbbe33e3f4d0931"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5dbbe33e3f4d0931(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DBBE33E3F4D0931,
        GROUP_NAME,
        "count_rust_a_z_4_a_5dbbe33e3f4d0931"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5dbbe33e3f4d0931)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5dbbe33e3f4d0931)]
    fn reference_5dbbe33e3f4d0931(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5dbbe33e3f4d0931"
        );
        std::hint::black_box(result)
    }
    fn setup_native_db512f61dec47a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DB512F61DEC47A1C,
        GROUP_NAME,
        "count_pcre_inettvbrowser_0_9_1_db512f61dec47a1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::space_run(args = (8usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::alternating(args = (10usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_db512f61dec47a1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_db512f61dec47a1c)]
    fn native_db512f61dec47a1c(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_db512f61dec47a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_db512f61dec47a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DB512F61DEC47A1C,
        GROUP_NAME,
        "count_rust_inettvbrowser_0_9_1_db512f61dec47a1c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_db512f61dec47a1c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_db512f61dec47a1c)]
    fn rust_db512f61dec47a1c(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_db512f61dec47a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_db512f61dec47a1c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DB512F61DEC47A1C,
        GROUP_NAME,
        "count_rust_inettvbrowser_0_9_1_db512f61dec47a1c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_db512f61dec47a1c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_db512f61dec47a1c)]
    fn reference_db512f61dec47a1c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_db512f61dec47a1c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0189f11f5a55b926(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0189F11F5A55B926,
        GROUP_NAME,
        "count_pcre_inettvbrowser_0_9_1_0189f11f5a55b926"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::space_run(args = (8usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::alternating(args = (10usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0189f11f5a55b926)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0189f11f5a55b926)]
    fn native_0189f11f5a55b926(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0189f11f5a55b926"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0189f11f5a55b926(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0189F11F5A55B926,
        GROUP_NAME,
        "count_rust_inettvbrowser_0_9_1_0189f11f5a55b926"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0189f11f5a55b926)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0189f11f5a55b926)]
    fn rust_0189f11f5a55b926(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0189f11f5a55b926"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0189f11f5a55b926(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0189F11F5A55B926,
        GROUP_NAME,
        "count_rust_inettvbrowser_0_9_1_0189f11f5a55b926"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0189f11f5a55b926)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0189f11f5a55b926)]
    fn reference_0189f11f5a55b926(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0189f11f5a55b926"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_11bf7e17514296f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11BF7E17514296F9,
        GROUP_NAME,
        "count_rust_my_x09_x20_1_11bf7e17514296f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11bf7e17514296f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11bf7e17514296f9)]
    fn rust_11bf7e17514296f9(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11bf7e17514296f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11bf7e17514296f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11BF7E17514296F9,
        GROUP_NAME,
        "count_rust_my_x09_x20_1_11bf7e17514296f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11bf7e17514296f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11bf7e17514296f9)]
    fn reference_11bf7e17514296f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11bf7e17514296f9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c99edda390c50782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C99EDDA390C50782,
        GROUP_NAME,
        "count_pcre_mozilla_1_200_duckduckgo_c99edda390c50782"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c99edda390c50782)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c99edda390c50782)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c99edda390c50782)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c99edda390c50782)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c99edda390c50782)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c99edda390c50782)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c99edda390c50782)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c99edda390c50782)]
    #[bench::space_run(args = (8usize), setup = setup_native_c99edda390c50782)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c99edda390c50782)]
    #[bench::alternating(args = (10usize), setup = setup_native_c99edda390c50782)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c99edda390c50782)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c99edda390c50782)]
    fn native_c99edda390c50782(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c99edda390c50782"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c99edda390c50782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C99EDDA390C50782,
        GROUP_NAME,
        "count_rust_mozilla_1_200_duckduckgo_c99edda390c50782"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c99edda390c50782)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c99edda390c50782)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c99edda390c50782)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c99edda390c50782)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c99edda390c50782)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c99edda390c50782)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c99edda390c50782)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c99edda390c50782)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c99edda390c50782)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c99edda390c50782)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c99edda390c50782)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c99edda390c50782)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c99edda390c50782)]
    fn rust_c99edda390c50782(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c99edda390c50782"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c99edda390c50782(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C99EDDA390C50782,
        GROUP_NAME,
        "count_rust_mozilla_1_200_duckduckgo_c99edda390c50782"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c99edda390c50782)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c99edda390c50782)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c99edda390c50782)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c99edda390c50782)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c99edda390c50782)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c99edda390c50782)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c99edda390c50782)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c99edda390c50782)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c99edda390c50782)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c99edda390c50782)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c99edda390c50782)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c99edda390c50782)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c99edda390c50782)]
    fn reference_c99edda390c50782(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c99edda390c50782"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f372a918c8e99452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F372A918C8E99452,
        GROUP_NAME,
        "count_pcre_chrome_1_200_mms_f372a918c8e99452"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f372a918c8e99452)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f372a918c8e99452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f372a918c8e99452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f372a918c8e99452)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f372a918c8e99452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f372a918c8e99452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f372a918c8e99452)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f372a918c8e99452)]
    #[bench::space_run(args = (8usize), setup = setup_native_f372a918c8e99452)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f372a918c8e99452)]
    #[bench::alternating(args = (10usize), setup = setup_native_f372a918c8e99452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f372a918c8e99452)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f372a918c8e99452)]
    fn native_f372a918c8e99452(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f372a918c8e99452"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f372a918c8e99452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F372A918C8E99452,
        GROUP_NAME,
        "count_rust_chrome_1_200_mms_f372a918c8e99452"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f372a918c8e99452)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f372a918c8e99452)]
    fn rust_f372a918c8e99452(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f372a918c8e99452"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f372a918c8e99452(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F372A918C8E99452,
        GROUP_NAME,
        "count_rust_chrome_1_200_mms_f372a918c8e99452"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f372a918c8e99452)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f372a918c8e99452)]
    fn reference_f372a918c8e99452(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f372a918c8e99452"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2931e5d2e9dca366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2931E5D2E9DCA366,
        GROUP_NAME,
        "count_pcre_chrome_1_300_opr_2931e5d2e9dca366"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::space_run(args = (8usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::alternating(args = (10usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2931e5d2e9dca366)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2931e5d2e9dca366)]
    fn native_2931e5d2e9dca366(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2931e5d2e9dca366"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2931e5d2e9dca366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2931E5D2E9DCA366,
        GROUP_NAME,
        "count_rust_chrome_1_300_opr_2931e5d2e9dca366"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2931e5d2e9dca366)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2931e5d2e9dca366)]
    fn rust_2931e5d2e9dca366(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2931e5d2e9dca366"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2931e5d2e9dca366(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2931E5D2E9DCA366,
        GROUP_NAME,
        "count_rust_chrome_1_300_opr_2931e5d2e9dca366"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2931e5d2e9dca366)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2931e5d2e9dca366)]
    fn reference_2931e5d2e9dca366(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2931e5d2e9dca366"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6733a416851e832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B6733A416851E832,
        GROUP_NAME,
        "count_pcre_mobile_safari_1_300_b6733a416851e832"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b6733a416851e832)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6733a416851e832)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6733a416851e832)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6733a416851e832)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6733a416851e832)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6733a416851e832)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6733a416851e832)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6733a416851e832)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6733a416851e832)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6733a416851e832)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6733a416851e832)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6733a416851e832)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6733a416851e832)]
    fn native_b6733a416851e832(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6733a416851e832"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6733a416851e832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B6733A416851E832,
        GROUP_NAME,
        "count_rust_mobile_safari_1_300_b6733a416851e832"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b6733a416851e832)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6733a416851e832)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6733a416851e832)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6733a416851e832)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6733a416851e832)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6733a416851e832)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6733a416851e832)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6733a416851e832)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6733a416851e832)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6733a416851e832)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6733a416851e832)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6733a416851e832)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6733a416851e832)]
    fn rust_b6733a416851e832(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6733a416851e832"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6733a416851e832(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6733A416851E832,
        GROUP_NAME,
        "count_rust_mobile_safari_1_300_b6733a416851e832"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6733a416851e832)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6733a416851e832)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6733a416851e832)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6733a416851e832)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6733a416851e832)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6733a416851e832)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6733a416851e832)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6733a416851e832)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6733a416851e832)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6733a416851e832)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6733a416851e832)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6733a416851e832)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6733a416851e832)]
    fn reference_b6733a416851e832(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6733a416851e832"
        );
        std::hint::black_box(result)
    }
    fn setup_native_760296ffe4480283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_760296FFE4480283,
        GROUP_NAME,
        "count_pcre_mobile_1_300_chrome_760296ffe4480283"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_760296ffe4480283)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_760296ffe4480283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_760296ffe4480283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_760296ffe4480283)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_760296ffe4480283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_760296ffe4480283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_760296ffe4480283)]
    #[bench::zero_run(args = (7usize), setup = setup_native_760296ffe4480283)]
    #[bench::space_run(args = (8usize), setup = setup_native_760296ffe4480283)]
    #[bench::newline_run(args = (9usize), setup = setup_native_760296ffe4480283)]
    #[bench::alternating(args = (10usize), setup = setup_native_760296ffe4480283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_760296ffe4480283)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_760296ffe4480283)]
    fn native_760296ffe4480283(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_760296ffe4480283"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_760296ffe4480283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_760296FFE4480283,
        GROUP_NAME,
        "count_rust_mobile_1_300_chrome_760296ffe4480283"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_760296ffe4480283)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_760296ffe4480283)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_760296ffe4480283)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_760296ffe4480283)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_760296ffe4480283)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_760296ffe4480283)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_760296ffe4480283)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_760296ffe4480283)]
    #[bench::space_run(args = (8usize), setup = setup_rust_760296ffe4480283)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_760296ffe4480283)]
    #[bench::alternating(args = (10usize), setup = setup_rust_760296ffe4480283)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_760296ffe4480283)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_760296ffe4480283)]
    fn rust_760296ffe4480283(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_760296ffe4480283"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_760296ffe4480283(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_760296FFE4480283,
        GROUP_NAME,
        "count_rust_mobile_1_300_chrome_760296ffe4480283"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_760296ffe4480283)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_760296ffe4480283)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_760296ffe4480283)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_760296ffe4480283)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_760296ffe4480283)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_760296ffe4480283)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_760296ffe4480283)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_760296ffe4480283)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_760296ffe4480283)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_760296ffe4480283)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_760296ffe4480283)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_760296ffe4480283)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_760296ffe4480283)]
    fn reference_760296ffe4480283(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_760296ffe4480283"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c4cde57887899e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C4CDE57887899E8A,
        GROUP_NAME,
        "count_pcre_version_1_300_chrome_c4cde57887899e8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::space_run(args = (8usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::alternating(args = (10usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c4cde57887899e8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c4cde57887899e8a)]
    fn native_c4cde57887899e8a(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c4cde57887899e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c4cde57887899e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C4CDE57887899E8A,
        GROUP_NAME,
        "count_rust_version_1_300_chrome_c4cde57887899e8a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c4cde57887899e8a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c4cde57887899e8a)]
    fn rust_c4cde57887899e8a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c4cde57887899e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c4cde57887899e8a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C4CDE57887899E8A,
        GROUP_NAME,
        "count_rust_version_1_300_chrome_c4cde57887899e8a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c4cde57887899e8a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c4cde57887899e8a)]
    fn reference_c4cde57887899e8a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c4cde57887899e8a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e67c4f7a1c97966a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E67C4F7A1C97966A,
        GROUP_NAME,
        "count_pcre_wv_1_300_chrome_e67c4f7a1c97966a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::space_run(args = (8usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::alternating(args = (10usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e67c4f7a1c97966a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e67c4f7a1c97966a)]
    fn native_e67c4f7a1c97966a(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e67c4f7a1c97966a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e67c4f7a1c97966a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E67C4F7A1C97966A,
        GROUP_NAME,
        "count_rust_wv_1_300_chrome_e67c4f7a1c97966a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e67c4f7a1c97966a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e67c4f7a1c97966a)]
    fn rust_e67c4f7a1c97966a(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e67c4f7a1c97966a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e67c4f7a1c97966a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E67C4F7A1C97966A,
        GROUP_NAME,
        "count_rust_wv_1_300_chrome_e67c4f7a1c97966a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e67c4f7a1c97966a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e67c4f7a1c97966a)]
    fn reference_e67c4f7a1c97966a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e67c4f7a1c97966a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e017ffce47ed93a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E017FFCE47ED93A1,
        GROUP_NAME,
        "count_rust_x_da_fa_f_e017ffce47ed93a1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e017ffce47ed93a1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e017ffce47ed93a1)]
    fn rust_e017ffce47ed93a1(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e017ffce47ed93a1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e017ffce47ed93a1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E017FFCE47ED93A1,
        GROUP_NAME,
        "count_rust_x_da_fa_f_e017ffce47ed93a1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e017ffce47ed93a1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e017ffce47ed93a1)]
    fn reference_e017ffce47ed93a1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e017ffce47ed93a1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b1094c50a64179fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B1094C50A64179FD,
        GROUP_NAME,
        "count_rust_x50_x4b_x01_x02_b1094c50a64179fd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b1094c50a64179fd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b1094c50a64179fd)]
    fn rust_b1094c50a64179fd(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b1094c50a64179fd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b1094c50a64179fd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B1094C50A64179FD,
        GROUP_NAME,
        "count_rust_x50_x4b_x01_x02_b1094c50a64179fd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b1094c50a64179fd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b1094c50a64179fd)]
    fn reference_b1094c50a64179fd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b1094c50a64179fd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a5f3fb7f709c3378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A5F3FB7F709C3378,
        GROUP_NAME,
        "count_rust_names_w_1_12_a5f3fb7f709c3378"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a5f3fb7f709c3378)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a5f3fb7f709c3378)]
    fn rust_a5f3fb7f709c3378(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a5f3fb7f709c3378"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a5f3fb7f709c3378(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A5F3FB7F709C3378,
        GROUP_NAME,
        "count_rust_names_w_1_12_a5f3fb7f709c3378"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a5f3fb7f709c3378)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a5f3fb7f709c3378)]
    fn reference_a5f3fb7f709c3378(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a5f3fb7f709c3378"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e0818eae17ac1c6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E0818EAE17AC1C6F,
        GROUP_NAME,
        "count_pcre_android_application_1_300_e0818eae17ac1c6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::space_run(args = (8usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::alternating(args = (10usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e0818eae17ac1c6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e0818eae17ac1c6f)]
    fn native_e0818eae17ac1c6f(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e0818eae17ac1c6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e0818eae17ac1c6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E0818EAE17AC1C6F,
        GROUP_NAME,
        "count_rust_android_application_1_300_e0818eae17ac1c6f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e0818eae17ac1c6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e0818eae17ac1c6f)]
    fn rust_e0818eae17ac1c6f(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e0818eae17ac1c6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e0818eae17ac1c6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E0818EAE17AC1C6F,
        GROUP_NAME,
        "count_rust_android_application_1_300_e0818eae17ac1c6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e0818eae17ac1c6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e0818eae17ac1c6f)]
    fn reference_e0818eae17ac1c6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e0818eae17ac1c6f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_44865d5e215d457e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_44865D5E215D457E,
        GROUP_NAME,
        "count_pcre_android_1_200_sony_44865d5e215d457e"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_44865d5e215d457e)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_44865d5e215d457e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_44865d5e215d457e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_44865d5e215d457e)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_44865d5e215d457e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_44865d5e215d457e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_44865d5e215d457e)]
    #[bench::zero_run(args = (7usize), setup = setup_native_44865d5e215d457e)]
    #[bench::space_run(args = (8usize), setup = setup_native_44865d5e215d457e)]
    #[bench::newline_run(args = (9usize), setup = setup_native_44865d5e215d457e)]
    #[bench::alternating(args = (10usize), setup = setup_native_44865d5e215d457e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_44865d5e215d457e)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_44865d5e215d457e)]
    fn native_44865d5e215d457e(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_44865d5e215d457e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44865d5e215d457e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44865D5E215D457E,
        GROUP_NAME,
        "count_rust_android_1_200_sony_44865d5e215d457e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44865d5e215d457e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44865d5e215d457e)]
    fn rust_44865d5e215d457e(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44865d5e215d457e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44865d5e215d457e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44865D5E215D457E,
        GROUP_NAME,
        "count_rust_android_1_200_sony_44865d5e215d457e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44865d5e215d457e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44865d5e215d457e)]
    fn reference_44865d5e215d457e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44865d5e215d457e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca83952c737b6804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA83952C737B6804,
        GROUP_NAME,
        "count_pcre_applewebkit_1_200_nx_ca83952c737b6804"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca83952c737b6804)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca83952c737b6804)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca83952c737b6804)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca83952c737b6804)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca83952c737b6804)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca83952c737b6804)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca83952c737b6804)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca83952c737b6804)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca83952c737b6804)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca83952c737b6804)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca83952c737b6804)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca83952c737b6804)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca83952c737b6804)]
    fn native_ca83952c737b6804(input: support::Input) -> usize {
        let result = native_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca83952c737b6804"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca83952c737b6804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA83952C737B6804,
        GROUP_NAME,
        "count_rust_applewebkit_1_200_nx_ca83952c737b6804"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca83952c737b6804)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca83952c737b6804)]
    fn rust_ca83952c737b6804(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca83952c737b6804"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca83952c737b6804(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA83952C737B6804,
        GROUP_NAME,
        "count_rust_applewebkit_1_200_nx_ca83952c737b6804"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca83952c737b6804)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca83952c737b6804)]
    fn reference_ca83952c737b6804(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca83952c737b6804"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_04bf8280d87e787f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_04BF8280D87E787F, GROUP_NAME, "count_rust_w_1_2_04bf8280d87e787f")]
    #[bench::empty(args = (0usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_04bf8280d87e787f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_04bf8280d87e787f)]
    fn rust_04bf8280d87e787f(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_04bf8280d87e787f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_04bf8280d87e787f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_04BF8280D87E787F,
        GROUP_NAME,
        "count_rust_w_1_2_04bf8280d87e787f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_04bf8280d87e787f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_04bf8280d87e787f)]
    fn reference_04bf8280d87e787f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_04bf8280d87e787f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1a7f985fa4091aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1A7F985FA4091AA1,
        GROUP_NAME,
        "count_rust_widgetconfig_1_6_code_1a7f985fa4091aa1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1a7f985fa4091aa1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1a7f985fa4091aa1)]
    fn rust_1a7f985fa4091aa1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1a7f985fa4091aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1a7f985fa4091aa1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1A7F985FA4091AA1,
        GROUP_NAME,
        "count_rust_widgetconfig_1_6_code_1a7f985fa4091aa1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1a7f985fa4091aa1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1a7f985fa4091aa1)]
    fn reference_1a7f985fa4091aa1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1a7f985fa4091aa1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_477baf4d49a75165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_477BAF4D49A75165,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_477baf4d49a75165"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::space_run(args = (8usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::alternating(args = (10usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_477baf4d49a75165)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_477baf4d49a75165)]
    fn rust_477baf4d49a75165(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_477baf4d49a75165"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_477baf4d49a75165(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_477BAF4D49A75165,
        GROUP_NAME,
        "count_rust_autodiscover_autodiscover_js_477baf4d49a75165"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_477baf4d49a75165)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_477baf4d49a75165)]
    fn reference_477baf4d49a75165(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_477baf4d49a75165"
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
                criterion::BenchmarkId::new(NATIVE_32FB01ABB59B6456.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_32fb01abb59b6456(regime);
                    bencher.iter(|| native_32fb01abb59b6456(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32FB01ABB59B6456.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32fb01abb59b6456(regime);
                    bencher.iter(|| rust_32fb01abb59b6456(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32FB01ABB59B6456.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32fb01abb59b6456(regime);
                    bencher.iter(|| reference_32fb01abb59b6456(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4BAA73002B055B88.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4baa73002b055b88(regime);
                    bencher.iter(|| rust_4baa73002b055b88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4BAA73002B055B88.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4baa73002b055b88(regime);
                    bencher.iter(|| reference_4baa73002b055b88(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE0240A4C82FD3EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be0240a4c82fd3ee(regime);
                    bencher.iter(|| rust_be0240a4c82fd3ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE0240A4C82FD3EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be0240a4c82fd3ee(regime);
                    bencher.iter(|| reference_be0240a4c82fd3ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26C4EE2A818E4B5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26c4ee2a818e4b5c(regime);
                    bencher.iter(|| rust_26c4ee2a818e4b5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26C4EE2A818E4B5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26c4ee2a818e4b5c(regime);
                    bencher.iter(|| reference_26c4ee2a818e4b5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9F51A4C063A95EC6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9f51a4c063a95ec6(regime);
                    bencher.iter(|| rust_9f51a4c063a95ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9F51A4C063A95EC6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9f51a4c063a95ec6(regime);
                    bencher.iter(|| reference_9f51a4c063a95ec6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CD3EE9876C9F4F97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cd3ee9876c9f4f97(regime);
                    bencher.iter(|| rust_cd3ee9876c9f4f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CD3EE9876C9F4F97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cd3ee9876c9f4f97(regime);
                    bencher.iter(|| reference_cd3ee9876c9f4f97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D7D663678650CC6B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d7d663678650cc6b(regime);
                    bencher.iter(|| rust_d7d663678650cc6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D7D663678650CC6B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d7d663678650cc6b(regime);
                    bencher.iter(|| reference_d7d663678650cc6b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B68B36E44B1520ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b68b36e44b1520ed(regime);
                    bencher.iter(|| native_b68b36e44b1520ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B68B36E44B1520ED.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b68b36e44b1520ed(regime);
                    bencher.iter(|| rust_b68b36e44b1520ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B68B36E44B1520ED.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b68b36e44b1520ed(regime);
                    bencher.iter(|| reference_b68b36e44b1520ed(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_39E0D4D1956858C5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_39e0d4d1956858c5(regime);
                    bencher.iter(|| rust_39e0d4d1956858c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_39E0D4D1956858C5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_39e0d4d1956858c5(regime);
                    bencher.iter(|| reference_39e0d4d1956858c5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3B61B23B110E6AD4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3b61b23b110e6ad4(regime);
                    bencher.iter(|| rust_3b61b23b110e6ad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3B61B23B110E6AD4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3b61b23b110e6ad4(regime);
                    bencher.iter(|| reference_3b61b23b110e6ad4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E451D5855A334589.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e451d5855a334589(regime);
                    bencher.iter(|| rust_e451d5855a334589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E451D5855A334589.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e451d5855a334589(regime);
                    bencher.iter(|| reference_e451d5855a334589(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F2EC85190D088F52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f2ec85190d088f52(regime);
                    bencher.iter(|| rust_f2ec85190d088f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F2EC85190D088F52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f2ec85190d088f52(regime);
                    bencher.iter(|| reference_f2ec85190d088f52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DBBE33E3F4D0931.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5dbbe33e3f4d0931(regime);
                    bencher.iter(|| rust_5dbbe33e3f4d0931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DBBE33E3F4D0931.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5dbbe33e3f4d0931(regime);
                    bencher.iter(|| reference_5dbbe33e3f4d0931(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DB512F61DEC47A1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_db512f61dec47a1c(regime);
                    bencher.iter(|| native_db512f61dec47a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DB512F61DEC47A1C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_db512f61dec47a1c(regime);
                    bencher.iter(|| rust_db512f61dec47a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DB512F61DEC47A1C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_db512f61dec47a1c(regime);
                    bencher.iter(|| reference_db512f61dec47a1c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0189F11F5A55B926.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0189f11f5a55b926(regime);
                    bencher.iter(|| native_0189f11f5a55b926(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0189F11F5A55B926.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0189f11f5a55b926(regime);
                    bencher.iter(|| rust_0189f11f5a55b926(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0189F11F5A55B926.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0189f11f5a55b926(regime);
                    bencher.iter(|| reference_0189f11f5a55b926(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_11BF7E17514296F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11bf7e17514296f9(regime);
                    bencher.iter(|| rust_11bf7e17514296f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11BF7E17514296F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11bf7e17514296f9(regime);
                    bencher.iter(|| reference_11bf7e17514296f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C99EDDA390C50782.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c99edda390c50782(regime);
                    bencher.iter(|| native_c99edda390c50782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C99EDDA390C50782.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c99edda390c50782(regime);
                    bencher.iter(|| rust_c99edda390c50782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C99EDDA390C50782.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c99edda390c50782(regime);
                    bencher.iter(|| reference_c99edda390c50782(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F372A918C8E99452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f372a918c8e99452(regime);
                    bencher.iter(|| native_f372a918c8e99452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F372A918C8E99452.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f372a918c8e99452(regime);
                    bencher.iter(|| rust_f372a918c8e99452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F372A918C8E99452.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f372a918c8e99452(regime);
                    bencher.iter(|| reference_f372a918c8e99452(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2931E5D2E9DCA366.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2931e5d2e9dca366(regime);
                    bencher.iter(|| native_2931e5d2e9dca366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2931E5D2E9DCA366.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2931e5d2e9dca366(regime);
                    bencher.iter(|| rust_2931e5d2e9dca366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2931E5D2E9DCA366.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2931e5d2e9dca366(regime);
                    bencher.iter(|| reference_2931e5d2e9dca366(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6733A416851E832.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6733a416851e832(regime);
                    bencher.iter(|| native_b6733a416851e832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6733A416851E832.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6733a416851e832(regime);
                    bencher.iter(|| rust_b6733a416851e832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6733A416851E832.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6733a416851e832(regime);
                    bencher.iter(|| reference_b6733a416851e832(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_760296FFE4480283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_760296ffe4480283(regime);
                    bencher.iter(|| native_760296ffe4480283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_760296FFE4480283.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_760296ffe4480283(regime);
                    bencher.iter(|| rust_760296ffe4480283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_760296FFE4480283.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_760296ffe4480283(regime);
                    bencher.iter(|| reference_760296ffe4480283(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C4CDE57887899E8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c4cde57887899e8a(regime);
                    bencher.iter(|| native_c4cde57887899e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C4CDE57887899E8A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c4cde57887899e8a(regime);
                    bencher.iter(|| rust_c4cde57887899e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C4CDE57887899E8A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c4cde57887899e8a(regime);
                    bencher.iter(|| reference_c4cde57887899e8a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E67C4F7A1C97966A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e67c4f7a1c97966a(regime);
                    bencher.iter(|| native_e67c4f7a1c97966a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E67C4F7A1C97966A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e67c4f7a1c97966a(regime);
                    bencher.iter(|| rust_e67c4f7a1c97966a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E67C4F7A1C97966A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e67c4f7a1c97966a(regime);
                    bencher.iter(|| reference_e67c4f7a1c97966a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E017FFCE47ED93A1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e017ffce47ed93a1(regime);
                    bencher.iter(|| rust_e017ffce47ed93a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E017FFCE47ED93A1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e017ffce47ed93a1(regime);
                    bencher.iter(|| reference_e017ffce47ed93a1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B1094C50A64179FD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b1094c50a64179fd(regime);
                    bencher.iter(|| rust_b1094c50a64179fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B1094C50A64179FD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b1094c50a64179fd(regime);
                    bencher.iter(|| reference_b1094c50a64179fd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A5F3FB7F709C3378.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a5f3fb7f709c3378(regime);
                    bencher.iter(|| rust_a5f3fb7f709c3378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A5F3FB7F709C3378.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a5f3fb7f709c3378(regime);
                    bencher.iter(|| reference_a5f3fb7f709c3378(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E0818EAE17AC1C6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e0818eae17ac1c6f(regime);
                    bencher.iter(|| native_e0818eae17ac1c6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E0818EAE17AC1C6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e0818eae17ac1c6f(regime);
                    bencher.iter(|| rust_e0818eae17ac1c6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E0818EAE17AC1C6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e0818eae17ac1c6f(regime);
                    bencher.iter(|| reference_e0818eae17ac1c6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_44865D5E215D457E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_44865d5e215d457e(regime);
                    bencher.iter(|| native_44865d5e215d457e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44865D5E215D457E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44865d5e215d457e(regime);
                    bencher.iter(|| rust_44865d5e215d457e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44865D5E215D457E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44865d5e215d457e(regime);
                    bencher.iter(|| reference_44865d5e215d457e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA83952C737B6804.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca83952c737b6804(regime);
                    bencher.iter(|| native_ca83952c737b6804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA83952C737B6804.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca83952c737b6804(regime);
                    bencher.iter(|| rust_ca83952c737b6804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA83952C737B6804.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca83952c737b6804(regime);
                    bencher.iter(|| reference_ca83952c737b6804(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_04BF8280D87E787F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_04bf8280d87e787f(regime);
                    bencher.iter(|| rust_04bf8280d87e787f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_04BF8280D87E787F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_04bf8280d87e787f(regime);
                    bencher.iter(|| reference_04bf8280d87e787f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1A7F985FA4091AA1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1a7f985fa4091aa1(regime);
                    bencher.iter(|| rust_1a7f985fa4091aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1A7F985FA4091AA1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1a7f985fa4091aa1(regime);
                    bencher.iter(|| reference_1a7f985fa4091aa1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_477BAF4D49A75165.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_477baf4d49a75165(regime);
                    bencher.iter(|| rust_477baf4d49a75165(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_477BAF4D49A75165.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_477baf4d49a75165(regime);
                    bencher.iter(|| reference_477baf4d49a75165(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_32FB01ABB59B6456 , RUST_32FB01ABB59B6456 , REFERENCE_32FB01ABB59B6456 , RUST_4BAA73002B055B88 , REFERENCE_4BAA73002B055B88 , RUST_BE0240A4C82FD3EE , REFERENCE_BE0240A4C82FD3EE , RUST_26C4EE2A818E4B5C , REFERENCE_26C4EE2A818E4B5C , RUST_9F51A4C063A95EC6 , REFERENCE_9F51A4C063A95EC6 , RUST_CD3EE9876C9F4F97 , REFERENCE_CD3EE9876C9F4F97 , RUST_D7D663678650CC6B , REFERENCE_D7D663678650CC6B , NATIVE_B68B36E44B1520ED , RUST_B68B36E44B1520ED , REFERENCE_B68B36E44B1520ED , RUST_39E0D4D1956858C5 , REFERENCE_39E0D4D1956858C5 , RUST_3B61B23B110E6AD4 , REFERENCE_3B61B23B110E6AD4 , RUST_E451D5855A334589 , REFERENCE_E451D5855A334589 , RUST_F2EC85190D088F52 , REFERENCE_F2EC85190D088F52 , RUST_5DBBE33E3F4D0931 , REFERENCE_5DBBE33E3F4D0931 , NATIVE_DB512F61DEC47A1C , RUST_DB512F61DEC47A1C , REFERENCE_DB512F61DEC47A1C , NATIVE_0189F11F5A55B926 , RUST_0189F11F5A55B926 , REFERENCE_0189F11F5A55B926 , RUST_11BF7E17514296F9 , REFERENCE_11BF7E17514296F9 , NATIVE_C99EDDA390C50782 , RUST_C99EDDA390C50782 , REFERENCE_C99EDDA390C50782 , NATIVE_F372A918C8E99452 , RUST_F372A918C8E99452 , REFERENCE_F372A918C8E99452 , NATIVE_2931E5D2E9DCA366 , RUST_2931E5D2E9DCA366 , REFERENCE_2931E5D2E9DCA366 , NATIVE_B6733A416851E832 , RUST_B6733A416851E832 , REFERENCE_B6733A416851E832 , NATIVE_760296FFE4480283 , RUST_760296FFE4480283 , REFERENCE_760296FFE4480283 , NATIVE_C4CDE57887899E8A , RUST_C4CDE57887899E8A , REFERENCE_C4CDE57887899E8A , NATIVE_E67C4F7A1C97966A , RUST_E67C4F7A1C97966A , REFERENCE_E67C4F7A1C97966A , RUST_E017FFCE47ED93A1 , REFERENCE_E017FFCE47ED93A1 , RUST_B1094C50A64179FD , REFERENCE_B1094C50A64179FD , RUST_A5F3FB7F709C3378 , REFERENCE_A5F3FB7F709C3378 , NATIVE_E0818EAE17AC1C6F , RUST_E0818EAE17AC1C6F , REFERENCE_E0818EAE17AC1C6F , NATIVE_44865D5E215D457E , RUST_44865D5E215D457E , REFERENCE_44865D5E215D457E , NATIVE_CA83952C737B6804 , RUST_CA83952C737B6804 , REFERENCE_CA83952C737B6804 , RUST_04BF8280D87E787F , REFERENCE_04BF8280D87E787F , RUST_1A7F985FA4091AA1 , REFERENCE_1A7F985FA4091AA1 , RUST_477BAF4D49A75165 , REFERENCE_477BAF4D49A75165] , } , } ,);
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
