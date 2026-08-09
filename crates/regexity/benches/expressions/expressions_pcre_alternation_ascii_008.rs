//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_alternation_ascii_008";
regexity::regex!(Native0, "0|[1-9][0-9]*", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "0|[1-9][0-9]*", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, ":|&#0*58;|&#x0*3a;|&colon;", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, ":|&#0*58;|&#x0*3a;|&colon;", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "md|mkdn?|mdown|markdown", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "md|mkdn?|mdown|markdown", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "(?:youtu\\.be/|youtube\\.com/(?:watch|embed|shorts|live))",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "(?:youtu\\.be/|youtube\\.com/(?:watch|embed|shorts|live))",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "self\\.DIE|THE_GUID_KEY", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "self\\.DIE|THE_GUID_KEY", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "GBSEQ_UPDATE-DATE|GBSEQ_CREATE-DATE",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "GBSEQ_UPDATE-DATE|GBSEQ_CREATE-DATE", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "msysgit|windows", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "msysgit|windows", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "AspiegelBot|PetalBot", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "AspiegelBot|PetalBot", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "(?x)// | /\\*", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "(?x)// | /\\*", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "psmelStartMenu|psmelDesktop", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "psmelStartMenu|psmelDesktop", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "BADD|Bad Error Happened|", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "BADD|Bad Error Happened|", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "Modification of a read-only value|Attempt to free unreferenced scalar|divided by zero",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "Modification of a read-only value|Attempt to free unreferenced scalar|divided by zero",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(
    Native12,
    "(?:InettvBrowser|TSBNetTV|NETTV|HBBTV)",
    dialect = Pcre
);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(
    Rust12,
    "(?:InettvBrowser|TSBNetTV|NETTV|HBBTV)",
    dialect = Rust
);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "syntax error|Compilation failed|Can't locate|Undefined subroutine",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "syntax error|Compilation failed|Can't locate|Undefined subroutine",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "(?x)<=|<|>=|>", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "(?x)<=|<|>=|>", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "&=|\\^=|<<=|>>=|\\|=", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "&=|\\^=|<<=|>>=|\\|=", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "possible typo|redefined|prototype mismatch|masks earlier declaration|redeclared",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "possible typo|redefined|prototype mismatch|masks earlier declaration|redeclared",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "Signed-off-by|Reviewed-by|Acked-by|Cc|Reported-by",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "Signed-off-by|Reviewed-by|Acked-by|Cc|Reported-by",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "!=|<=|>=|==|<|>", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "!=|<=|>=|==|<|>", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "(?:\\x3b|\\x26|\\x7C|%3b|%7c|%26)",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "(?:\\x3b|\\x26|\\x7C|%3b|%7c|%26)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(
    Native20,
    "_id|id_|_quantity|sign|active|total_|low_stock_",
    dialect = Pcre
);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(
    Rust20,
    "_id|id_|_quantity|sign|active|total_|low_stock_",
    dialect = Rust
);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "nexus|phylip|clustal|maf|stockholm|bl2seq|msf",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "nexus|phylip|clustal|maf|stockholm|bl2seq|msf",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "char|binary|blob|text|set|date|time|year|uuid",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "char|binary|blob|text|set|date|time|year|uuid",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(
    Native23,
    "img|br|input|hr|area|base|basefont|col|frame|isindex|link|meta|param",
    dialect = Pcre
);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(
    Rust23,
    "img|br|input|hr|area|base|basefont|col|frame|isindex|link|meta|param",
    dialect = Rust
);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "version|ls|cd|sysinfo|download|upload|shot|cp|mv|link|register|hid|compress|jobs|exit|tasklist|taskkill",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "version|ls|cd|sysinfo|download|upload|shot|cp|mv|link|register|hid|compress|jobs|exit|tasklist|taskkill",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
static ENTRIES: [support::Entry; 25usize] = [
    support::Entry {
        local: 0usize,
        index: 3693usize,
        id: "a4dbbffa47e928f4",
        pattern: "0|[1-9][0-9]*",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/version/regex.pm",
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
        index: 3739usize,
        id: "f072ad7756d5dbda",
        pattern: ":|&#0*58;|&#x0*3a;|&colon;",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 13544usize,
        id: "5331886adfceb2ad",
        pattern: "md|mkdn?|mdown|markdown",
        engine: "Ruby Onigmo",
        url: "https://github.com/gitlabhq/gitlabhq/blob/97b62765a0f7057825987fa10b274a48b677b047/app/models/wiki.rb",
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
        index: 1115usize,
        id: "b0a57a04d0651257",
        pattern: "(?:youtu\\.be/|youtube\\.com/(?:watch|embed|shorts|live))",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/youtube_tag.rb",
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
        index: 13727usize,
        id: "1b046c1de5182596",
        pattern: "self\\.DIE|THE_GUID_KEY",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_PoetRATPython.yar",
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
        index: 4852usize,
        id: "2d7d32a4d5e95fa0",
        pattern: "GBSEQ_UPDATE-DATE|GBSEQ_CREATE-DATE",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/gbxml.pm",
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
        index: 13566usize,
        id: "4355b4e3c7529d0e",
        pattern: "msysgit|windows",
        engine: "POSIX ERE (GNU grep)",
        url: "https://github.com/ohmyzsh/ohmyzsh/blob/146461f7c6d95f4ba1220559d66eb113418b40a8/tools/install.sh",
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
        index: 4640usize,
        id: "933d7222d2b19f59",
        pattern: "AspiegelBot|PetalBot",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 1768usize,
        id: "bb855b058987a9aa",
        pattern: "(?x)// | /\\*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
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
        index: 13670usize,
        id: "cce4108e160da9f0",
        pattern: "psmelStartMenu|psmelDesktop",
        engine: "W3C XML Schema regex",
        url: "https://github.com/keymanapp/keyboards/blob/fd6422e7a9157ef5184beeaf72f3d0c69754bd56/tools/kps.xsd",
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
        index: 4651usize,
        id: "2b9b9fd200d3fef6",
        pattern: "BADD|Bad Error Happened|",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_PoetRATPython.yar",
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
        index: 4983usize,
        id: "08dcb028ff0ea59b",
        pattern: "Modification of a read-only value|Attempt to free unreferenced scalar|divided by zero",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_tests.pl",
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
        index: 911usize,
        id: "6b6e1d2c4afde7d6",
        pattern: "(?:InettvBrowser|TSBNetTV|NETTV|HBBTV)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 13790usize,
        id: "b8462f1c47f8535d",
        pattern: "syntax error|Compilation failed|Can't locate|Undefined subroutine",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_tests.pl",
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
        index: 1769usize,
        id: "fcbb76b09706c1e3",
        pattern: "(?x)<=|<|>=|>",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/github/vscode-codeql/blob/f50e5f2756331d89a6b89e53dd28dbb3c903c4cc/syntaxes/ql.tmLanguage.json",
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
        index: 440usize,
        id: "1aa3775235a5f052",
        pattern: "&=|\\^=|<<=|>>=|\\|=",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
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
        index: 13655usize,
        id: "2789d6e2a3d0a67c",
        pattern: "possible typo|redefined|prototype mismatch|masks earlier declaration|redeclared",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_tests.pl",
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
        index: 5165usize,
        id: "8f804635dde1cc0f",
        pattern: "Signed-off-by|Reviewed-by|Acked-by|Cc|Reported-by",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/contrib/contacts/git-contacts",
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
        index: 255usize,
        id: "6b05b2fa68c8c9d5",
        pattern: "!=|<=|>=|==|<|>",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/ibraasif/capl-vector/blob/8e1a90b483521dc339faf9e1fb94ae91221a595d/syntaxes/capl.tmLanguage.json",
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
        index: 1024usize,
        id: "810f3316fa9670cc",
        pattern: "(?:\\x3b|\\x26|\\x7C|%3b|%7c|%26)",
        engine: "Suricata PCRE",
        url: "https://github.com/ptresearch/AttackDetection/blob/c97fab325bba4baaf7a80d1c2e398ffe7161a163/rConfig_rce/rconfig_rce.rules",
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
        index: 13024usize,
        id: "7cc055a941cb90a5",
        pattern: "_id|id_|_quantity|sign|active|total_|low_stock_",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/PrestaShopBundle/Entity/Repository/NormalizeFieldTrait.php",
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
        index: 13583usize,
        id: "99beab20911e5479",
        pattern: "nexus|phylip|clustal|maf|stockholm|bl2seq|msf",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/bin/bp_sreformat",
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
        index: 13147usize,
        id: "9e414f86ee8ffbe1",
        pattern: "char|binary|blob|text|set|date|time|year|uuid",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Table/Search.php",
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
        index: 13464usize,
        id: "d17070d4a43e52d3",
        pattern: "img|br|input|hr|area|base|basefont|col|frame|isindex|link|meta|param",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Utility/Text.php",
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
        index: 13889usize,
        id: "8dc5598007b9ff03",
        pattern: "version|ls|cd|sysinfo|download|upload|shot|cp|mv|link|register|hid|compress|jobs|exit|tasklist|taskkill",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_PoetRATPython.yar",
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
];
mod measurements {
    use super::*;
    fn setup_rust_a4dbbffa47e928f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A4DBBFFA47E928F4,
        GROUP_NAME,
        "count_rust_0_1_9_0_a4dbbffa47e928f4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a4dbbffa47e928f4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a4dbbffa47e928f4)]
    fn rust_a4dbbffa47e928f4(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a4dbbffa47e928f4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a4dbbffa47e928f4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A4DBBFFA47E928F4,
        GROUP_NAME,
        "count_rust_0_1_9_0_a4dbbffa47e928f4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a4dbbffa47e928f4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a4dbbffa47e928f4)]
    fn reference_a4dbbffa47e928f4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a4dbbffa47e928f4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f072ad7756d5dbda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F072AD7756D5DBDA,
        GROUP_NAME,
        "count_rust_0_58_x0_3a_f072ad7756d5dbda"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f072ad7756d5dbda)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f072ad7756d5dbda)]
    fn rust_f072ad7756d5dbda(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f072ad7756d5dbda"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f072ad7756d5dbda(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F072AD7756D5DBDA,
        GROUP_NAME,
        "count_rust_0_58_x0_3a_f072ad7756d5dbda"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f072ad7756d5dbda)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f072ad7756d5dbda)]
    fn reference_f072ad7756d5dbda(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f072ad7756d5dbda"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5331886adfceb2ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5331886ADFCEB2AD,
        GROUP_NAME,
        "count_rust_md_mkdn_mdown_markdown_5331886adfceb2ad"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5331886adfceb2ad)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5331886adfceb2ad)]
    fn rust_5331886adfceb2ad(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5331886adfceb2ad"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5331886adfceb2ad(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5331886ADFCEB2AD,
        GROUP_NAME,
        "count_rust_md_mkdn_mdown_markdown_5331886adfceb2ad"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5331886adfceb2ad)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5331886adfceb2ad)]
    fn reference_5331886adfceb2ad(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5331886adfceb2ad"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0a57a04d0651257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0A57A04D0651257,
        GROUP_NAME,
        "count_rust_youtu_be_youtube_com_b0a57a04d0651257"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0a57a04d0651257)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0a57a04d0651257)]
    fn rust_b0a57a04d0651257(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0a57a04d0651257"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0a57a04d0651257(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0A57A04D0651257,
        GROUP_NAME,
        "count_rust_youtu_be_youtube_com_b0a57a04d0651257"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0a57a04d0651257)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0a57a04d0651257)]
    fn reference_b0a57a04d0651257(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0a57a04d0651257"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b046c1de5182596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B046C1DE5182596,
        GROUP_NAME,
        "count_rust_self_die_the_guid_1b046c1de5182596"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b046c1de5182596)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b046c1de5182596)]
    fn rust_1b046c1de5182596(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b046c1de5182596"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b046c1de5182596(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B046C1DE5182596,
        GROUP_NAME,
        "count_rust_self_die_the_guid_1b046c1de5182596"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b046c1de5182596)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b046c1de5182596)]
    fn reference_1b046c1de5182596(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b046c1de5182596"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d7d32a4d5e95fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D7D32A4D5E95FA0,
        GROUP_NAME,
        "count_rust_gbseq_update_date_gbseq_2d7d32a4d5e95fa0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d7d32a4d5e95fa0)]
    fn rust_2d7d32a4d5e95fa0(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d7d32a4d5e95fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d7d32a4d5e95fa0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D7D32A4D5E95FA0,
        GROUP_NAME,
        "count_rust_gbseq_update_date_gbseq_2d7d32a4d5e95fa0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d7d32a4d5e95fa0)]
    fn reference_2d7d32a4d5e95fa0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d7d32a4d5e95fa0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4355b4e3c7529d0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4355B4E3C7529D0E,
        GROUP_NAME,
        "count_rust_msysgit_windows_4355b4e3c7529d0e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4355b4e3c7529d0e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4355b4e3c7529d0e)]
    fn rust_4355b4e3c7529d0e(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4355b4e3c7529d0e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4355b4e3c7529d0e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4355B4E3C7529D0E,
        GROUP_NAME,
        "count_rust_msysgit_windows_4355b4e3c7529d0e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4355b4e3c7529d0e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4355b4e3c7529d0e)]
    fn reference_4355b4e3c7529d0e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4355b4e3c7529d0e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_933d7222d2b19f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_933D7222D2B19F59,
        GROUP_NAME,
        "count_rust_aspiegelbot_petalbot_933d7222d2b19f59"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::space_run(args = (8usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::alternating(args = (10usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_933d7222d2b19f59)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_933d7222d2b19f59)]
    fn rust_933d7222d2b19f59(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_933d7222d2b19f59"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_933d7222d2b19f59(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_933D7222D2B19F59,
        GROUP_NAME,
        "count_rust_aspiegelbot_petalbot_933d7222d2b19f59"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_933d7222d2b19f59)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_933d7222d2b19f59)]
    fn reference_933d7222d2b19f59(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_933d7222d2b19f59"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bb855b058987a9aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BB855B058987A9AA, GROUP_NAME, "count_rust_x_bb855b058987a9aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bb855b058987a9aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bb855b058987a9aa)]
    fn rust_bb855b058987a9aa(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bb855b058987a9aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bb855b058987a9aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BB855B058987A9AA,
        GROUP_NAME,
        "count_rust_x_bb855b058987a9aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bb855b058987a9aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bb855b058987a9aa)]
    fn reference_bb855b058987a9aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bb855b058987a9aa"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cce4108e160da9f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CCE4108E160DA9F0,
        GROUP_NAME,
        "count_rust_psmelstartmenu_psmeldesktop_cce4108e160da9f0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cce4108e160da9f0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cce4108e160da9f0)]
    fn rust_cce4108e160da9f0(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cce4108e160da9f0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cce4108e160da9f0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CCE4108E160DA9F0,
        GROUP_NAME,
        "count_rust_psmelstartmenu_psmeldesktop_cce4108e160da9f0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cce4108e160da9f0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cce4108e160da9f0)]
    fn reference_cce4108e160da9f0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cce4108e160da9f0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2b9b9fd200d3fef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B9B9FD200D3FEF6,
        GROUP_NAME,
        "count_rust_badd_bad_error_happened_2b9b9fd200d3fef6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b9b9fd200d3fef6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b9b9fd200d3fef6)]
    fn rust_2b9b9fd200d3fef6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b9b9fd200d3fef6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b9b9fd200d3fef6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B9B9FD200D3FEF6,
        GROUP_NAME,
        "count_rust_badd_bad_error_happened_2b9b9fd200d3fef6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b9b9fd200d3fef6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b9b9fd200d3fef6)]
    fn reference_2b9b9fd200d3fef6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b9b9fd200d3fef6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_08dcb028ff0ea59b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_08DCB028FF0EA59B,
        GROUP_NAME,
        "count_rust_modification_of_a_read_08dcb028ff0ea59b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_08dcb028ff0ea59b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_08dcb028ff0ea59b)]
    fn rust_08dcb028ff0ea59b(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_08dcb028ff0ea59b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_08dcb028ff0ea59b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_08DCB028FF0EA59B,
        GROUP_NAME,
        "count_rust_modification_of_a_read_08dcb028ff0ea59b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_08dcb028ff0ea59b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_08dcb028ff0ea59b)]
    fn reference_08dcb028ff0ea59b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_08dcb028ff0ea59b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b6e1d2c4afde7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B6E1D2C4AFDE7D6,
        GROUP_NAME,
        "count_rust_inettvbrowser_tsbnettv_nettv_6b6e1d2c4afde7d6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b6e1d2c4afde7d6)]
    fn rust_6b6e1d2c4afde7d6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b6e1d2c4afde7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b6e1d2c4afde7d6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B6E1D2C4AFDE7D6,
        GROUP_NAME,
        "count_rust_inettvbrowser_tsbnettv_nettv_6b6e1d2c4afde7d6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b6e1d2c4afde7d6)]
    fn reference_6b6e1d2c4afde7d6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b6e1d2c4afde7d6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8462f1c47f8535d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8462F1C47F8535D,
        GROUP_NAME,
        "count_rust_syntax_error_compilation_fai_b8462f1c47f8535d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8462f1c47f8535d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8462f1c47f8535d)]
    fn rust_b8462f1c47f8535d(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8462f1c47f8535d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8462f1c47f8535d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8462F1C47F8535D,
        GROUP_NAME,
        "count_rust_syntax_error_compilation_fai_b8462f1c47f8535d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8462f1c47f8535d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8462f1c47f8535d)]
    fn reference_b8462f1c47f8535d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8462f1c47f8535d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fcbb76b09706c1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FCBB76B09706C1E3, GROUP_NAME, "count_rust_x_fcbb76b09706c1e3")]
    #[bench::empty(args = (0usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fcbb76b09706c1e3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fcbb76b09706c1e3)]
    fn rust_fcbb76b09706c1e3(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fcbb76b09706c1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fcbb76b09706c1e3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FCBB76B09706C1E3,
        GROUP_NAME,
        "count_rust_x_fcbb76b09706c1e3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fcbb76b09706c1e3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fcbb76b09706c1e3)]
    fn reference_fcbb76b09706c1e3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fcbb76b09706c1e3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1aa3775235a5f052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1AA3775235A5F052,
        GROUP_NAME,
        "count_rust_pattern_1aa3775235a5f052"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1aa3775235a5f052)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1aa3775235a5f052)]
    fn rust_1aa3775235a5f052(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1aa3775235a5f052"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1aa3775235a5f052(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1AA3775235A5F052,
        GROUP_NAME,
        "count_rust_pattern_1aa3775235a5f052"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1aa3775235a5f052)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1aa3775235a5f052)]
    fn reference_1aa3775235a5f052(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1aa3775235a5f052"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2789d6e2a3d0a67c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2789D6E2A3D0A67C,
        GROUP_NAME,
        "count_rust_possible_typo_redefined_prot_2789d6e2a3d0a67c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2789d6e2a3d0a67c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2789d6e2a3d0a67c)]
    fn rust_2789d6e2a3d0a67c(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2789d6e2a3d0a67c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2789d6e2a3d0a67c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2789D6E2A3D0A67C,
        GROUP_NAME,
        "count_rust_possible_typo_redefined_prot_2789d6e2a3d0a67c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2789d6e2a3d0a67c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2789d6e2a3d0a67c)]
    fn reference_2789d6e2a3d0a67c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2789d6e2a3d0a67c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f804635dde1cc0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8F804635DDE1CC0F,
        GROUP_NAME,
        "count_rust_signed_off_by_reviewed_8f804635dde1cc0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f804635dde1cc0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f804635dde1cc0f)]
    fn rust_8f804635dde1cc0f(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f804635dde1cc0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f804635dde1cc0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F804635DDE1CC0F,
        GROUP_NAME,
        "count_rust_signed_off_by_reviewed_8f804635dde1cc0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f804635dde1cc0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f804635dde1cc0f)]
    fn reference_8f804635dde1cc0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f804635dde1cc0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6b05b2fa68c8c9d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6B05B2FA68C8C9D5,
        GROUP_NAME,
        "count_rust_pattern_6b05b2fa68c8c9d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6b05b2fa68c8c9d5)]
    fn rust_6b05b2fa68c8c9d5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6b05b2fa68c8c9d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6b05b2fa68c8c9d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6B05B2FA68C8C9D5,
        GROUP_NAME,
        "count_rust_pattern_6b05b2fa68c8c9d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6b05b2fa68c8c9d5)]
    fn reference_6b05b2fa68c8c9d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6b05b2fa68c8c9d5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_810f3316fa9670cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_810F3316FA9670CC,
        GROUP_NAME,
        "count_rust_x3b_x26_x7c_3b_810f3316fa9670cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_810f3316fa9670cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_810f3316fa9670cc)]
    fn rust_810f3316fa9670cc(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_810f3316fa9670cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_810f3316fa9670cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_810F3316FA9670CC,
        GROUP_NAME,
        "count_rust_x3b_x26_x7c_3b_810f3316fa9670cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_810f3316fa9670cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_810f3316fa9670cc)]
    fn reference_810f3316fa9670cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_810f3316fa9670cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7cc055a941cb90a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7CC055A941CB90A5,
        GROUP_NAME,
        "count_rust_id_id_quantity_sign_7cc055a941cb90a5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7cc055a941cb90a5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7cc055a941cb90a5)]
    fn rust_7cc055a941cb90a5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7cc055a941cb90a5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7cc055a941cb90a5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7CC055A941CB90A5,
        GROUP_NAME,
        "count_rust_id_id_quantity_sign_7cc055a941cb90a5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7cc055a941cb90a5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7cc055a941cb90a5)]
    fn reference_7cc055a941cb90a5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7cc055a941cb90a5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99beab20911e5479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99BEAB20911E5479,
        GROUP_NAME,
        "count_rust_nexus_phylip_clustal_maf_99beab20911e5479"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99beab20911e5479)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99beab20911e5479)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99beab20911e5479)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99beab20911e5479)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99beab20911e5479)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99beab20911e5479)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99beab20911e5479)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99beab20911e5479)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99beab20911e5479)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99beab20911e5479)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99beab20911e5479)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99beab20911e5479)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99beab20911e5479)]
    fn rust_99beab20911e5479(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99beab20911e5479"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99beab20911e5479(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99BEAB20911E5479,
        GROUP_NAME,
        "count_rust_nexus_phylip_clustal_maf_99beab20911e5479"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99beab20911e5479)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99beab20911e5479)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99beab20911e5479)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99beab20911e5479)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99beab20911e5479)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99beab20911e5479)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99beab20911e5479)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99beab20911e5479)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99beab20911e5479)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99beab20911e5479)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99beab20911e5479)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99beab20911e5479)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99beab20911e5479)]
    fn reference_99beab20911e5479(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99beab20911e5479"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9e414f86ee8ffbe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9E414F86EE8FFBE1,
        GROUP_NAME,
        "count_rust_char_binary_blob_text_9e414f86ee8ffbe1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9e414f86ee8ffbe1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9e414f86ee8ffbe1)]
    fn rust_9e414f86ee8ffbe1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9e414f86ee8ffbe1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9e414f86ee8ffbe1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9E414F86EE8FFBE1,
        GROUP_NAME,
        "count_rust_char_binary_blob_text_9e414f86ee8ffbe1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9e414f86ee8ffbe1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9e414f86ee8ffbe1)]
    fn reference_9e414f86ee8ffbe1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9e414f86ee8ffbe1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d17070d4a43e52d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D17070D4A43E52D3,
        GROUP_NAME,
        "count_rust_img_br_input_hr_d17070d4a43e52d3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d17070d4a43e52d3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d17070d4a43e52d3)]
    fn rust_d17070d4a43e52d3(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d17070d4a43e52d3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d17070d4a43e52d3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D17070D4A43E52D3,
        GROUP_NAME,
        "count_rust_img_br_input_hr_d17070d4a43e52d3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d17070d4a43e52d3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d17070d4a43e52d3)]
    fn reference_d17070d4a43e52d3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d17070d4a43e52d3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8dc5598007b9ff03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8DC5598007B9FF03,
        GROUP_NAME,
        "count_rust_version_ls_cd_sysinfo_8dc5598007b9ff03"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8dc5598007b9ff03)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8dc5598007b9ff03)]
    fn rust_8dc5598007b9ff03(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8dc5598007b9ff03"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8dc5598007b9ff03(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8DC5598007B9FF03,
        GROUP_NAME,
        "count_rust_version_ls_cd_sysinfo_8dc5598007b9ff03"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8dc5598007b9ff03)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8dc5598007b9ff03)]
    fn reference_8dc5598007b9ff03(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8dc5598007b9ff03"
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
                criterion::BenchmarkId::new(RUST_A4DBBFFA47E928F4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a4dbbffa47e928f4(regime);
                    bencher.iter(|| rust_a4dbbffa47e928f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A4DBBFFA47E928F4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a4dbbffa47e928f4(regime);
                    bencher.iter(|| reference_a4dbbffa47e928f4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F072AD7756D5DBDA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f072ad7756d5dbda(regime);
                    bencher.iter(|| rust_f072ad7756d5dbda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F072AD7756D5DBDA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f072ad7756d5dbda(regime);
                    bencher.iter(|| reference_f072ad7756d5dbda(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5331886ADFCEB2AD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5331886adfceb2ad(regime);
                    bencher.iter(|| rust_5331886adfceb2ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5331886ADFCEB2AD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5331886adfceb2ad(regime);
                    bencher.iter(|| reference_5331886adfceb2ad(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0A57A04D0651257.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0a57a04d0651257(regime);
                    bencher.iter(|| rust_b0a57a04d0651257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0A57A04D0651257.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0a57a04d0651257(regime);
                    bencher.iter(|| reference_b0a57a04d0651257(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B046C1DE5182596.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b046c1de5182596(regime);
                    bencher.iter(|| rust_1b046c1de5182596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B046C1DE5182596.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b046c1de5182596(regime);
                    bencher.iter(|| reference_1b046c1de5182596(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D7D32A4D5E95FA0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d7d32a4d5e95fa0(regime);
                    bencher.iter(|| rust_2d7d32a4d5e95fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D7D32A4D5E95FA0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d7d32a4d5e95fa0(regime);
                    bencher.iter(|| reference_2d7d32a4d5e95fa0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4355B4E3C7529D0E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4355b4e3c7529d0e(regime);
                    bencher.iter(|| rust_4355b4e3c7529d0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4355B4E3C7529D0E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4355b4e3c7529d0e(regime);
                    bencher.iter(|| reference_4355b4e3c7529d0e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_933D7222D2B19F59.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_933d7222d2b19f59(regime);
                    bencher.iter(|| rust_933d7222d2b19f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_933D7222D2B19F59.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_933d7222d2b19f59(regime);
                    bencher.iter(|| reference_933d7222d2b19f59(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BB855B058987A9AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bb855b058987a9aa(regime);
                    bencher.iter(|| rust_bb855b058987a9aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BB855B058987A9AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bb855b058987a9aa(regime);
                    bencher.iter(|| reference_bb855b058987a9aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CCE4108E160DA9F0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cce4108e160da9f0(regime);
                    bencher.iter(|| rust_cce4108e160da9f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CCE4108E160DA9F0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cce4108e160da9f0(regime);
                    bencher.iter(|| reference_cce4108e160da9f0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2B9B9FD200D3FEF6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b9b9fd200d3fef6(regime);
                    bencher.iter(|| rust_2b9b9fd200d3fef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B9B9FD200D3FEF6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b9b9fd200d3fef6(regime);
                    bencher.iter(|| reference_2b9b9fd200d3fef6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_08DCB028FF0EA59B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_08dcb028ff0ea59b(regime);
                    bencher.iter(|| rust_08dcb028ff0ea59b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_08DCB028FF0EA59B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_08dcb028ff0ea59b(regime);
                    bencher.iter(|| reference_08dcb028ff0ea59b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B6E1D2C4AFDE7D6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b6e1d2c4afde7d6(regime);
                    bencher.iter(|| rust_6b6e1d2c4afde7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B6E1D2C4AFDE7D6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b6e1d2c4afde7d6(regime);
                    bencher.iter(|| reference_6b6e1d2c4afde7d6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8462F1C47F8535D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8462f1c47f8535d(regime);
                    bencher.iter(|| rust_b8462f1c47f8535d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8462F1C47F8535D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8462f1c47f8535d(regime);
                    bencher.iter(|| reference_b8462f1c47f8535d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FCBB76B09706C1E3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fcbb76b09706c1e3(regime);
                    bencher.iter(|| rust_fcbb76b09706c1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FCBB76B09706C1E3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fcbb76b09706c1e3(regime);
                    bencher.iter(|| reference_fcbb76b09706c1e3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1AA3775235A5F052.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1aa3775235a5f052(regime);
                    bencher.iter(|| rust_1aa3775235a5f052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1AA3775235A5F052.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1aa3775235a5f052(regime);
                    bencher.iter(|| reference_1aa3775235a5f052(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2789D6E2A3D0A67C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2789d6e2a3d0a67c(regime);
                    bencher.iter(|| rust_2789d6e2a3d0a67c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2789D6E2A3D0A67C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2789d6e2a3d0a67c(regime);
                    bencher.iter(|| reference_2789d6e2a3d0a67c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F804635DDE1CC0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f804635dde1cc0f(regime);
                    bencher.iter(|| rust_8f804635dde1cc0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F804635DDE1CC0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f804635dde1cc0f(regime);
                    bencher.iter(|| reference_8f804635dde1cc0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6B05B2FA68C8C9D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6b05b2fa68c8c9d5(regime);
                    bencher.iter(|| rust_6b05b2fa68c8c9d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6B05B2FA68C8C9D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6b05b2fa68c8c9d5(regime);
                    bencher.iter(|| reference_6b05b2fa68c8c9d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_810F3316FA9670CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_810f3316fa9670cc(regime);
                    bencher.iter(|| rust_810f3316fa9670cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_810F3316FA9670CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_810f3316fa9670cc(regime);
                    bencher.iter(|| reference_810f3316fa9670cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7CC055A941CB90A5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7cc055a941cb90a5(regime);
                    bencher.iter(|| rust_7cc055a941cb90a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7CC055A941CB90A5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7cc055a941cb90a5(regime);
                    bencher.iter(|| reference_7cc055a941cb90a5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99BEAB20911E5479.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99beab20911e5479(regime);
                    bencher.iter(|| rust_99beab20911e5479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99BEAB20911E5479.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99beab20911e5479(regime);
                    bencher.iter(|| reference_99beab20911e5479(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9E414F86EE8FFBE1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9e414f86ee8ffbe1(regime);
                    bencher.iter(|| rust_9e414f86ee8ffbe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9E414F86EE8FFBE1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9e414f86ee8ffbe1(regime);
                    bencher.iter(|| reference_9e414f86ee8ffbe1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D17070D4A43E52D3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d17070d4a43e52d3(regime);
                    bencher.iter(|| rust_d17070d4a43e52d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D17070D4A43E52D3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d17070d4a43e52d3(regime);
                    bencher.iter(|| reference_d17070d4a43e52d3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8DC5598007B9FF03.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8dc5598007b9ff03(regime);
                    bencher.iter(|| rust_8dc5598007b9ff03(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8DC5598007B9FF03.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8dc5598007b9ff03(regime);
                    bencher.iter(|| reference_8dc5598007b9ff03(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_A4DBBFFA47E928F4 , REFERENCE_A4DBBFFA47E928F4 , RUST_F072AD7756D5DBDA , REFERENCE_F072AD7756D5DBDA , RUST_5331886ADFCEB2AD , REFERENCE_5331886ADFCEB2AD , RUST_B0A57A04D0651257 , REFERENCE_B0A57A04D0651257 , RUST_1B046C1DE5182596 , REFERENCE_1B046C1DE5182596 , RUST_2D7D32A4D5E95FA0 , REFERENCE_2D7D32A4D5E95FA0 , RUST_4355B4E3C7529D0E , REFERENCE_4355B4E3C7529D0E , RUST_933D7222D2B19F59 , REFERENCE_933D7222D2B19F59 , RUST_BB855B058987A9AA , REFERENCE_BB855B058987A9AA , RUST_CCE4108E160DA9F0 , REFERENCE_CCE4108E160DA9F0 , RUST_2B9B9FD200D3FEF6 , REFERENCE_2B9B9FD200D3FEF6 , RUST_08DCB028FF0EA59B , REFERENCE_08DCB028FF0EA59B , RUST_6B6E1D2C4AFDE7D6 , REFERENCE_6B6E1D2C4AFDE7D6 , RUST_B8462F1C47F8535D , REFERENCE_B8462F1C47F8535D , RUST_FCBB76B09706C1E3 , REFERENCE_FCBB76B09706C1E3 , RUST_1AA3775235A5F052 , REFERENCE_1AA3775235A5F052 , RUST_2789D6E2A3D0A67C , REFERENCE_2789D6E2A3D0A67C , RUST_8F804635DDE1CC0F , REFERENCE_8F804635DDE1CC0F , RUST_6B05B2FA68C8C9D5 , REFERENCE_6B05B2FA68C8C9D5 , RUST_810F3316FA9670CC , REFERENCE_810F3316FA9670CC , RUST_7CC055A941CB90A5 , REFERENCE_7CC055A941CB90A5 , RUST_99BEAB20911E5479 , REFERENCE_99BEAB20911E5479 , RUST_9E414F86EE8FFBE1 , REFERENCE_9E414F86EE8FFBE1 , RUST_D17070D4A43E52D3 , REFERENCE_D17070D4A43E52D3 , RUST_8DC5598007B9FF03 , REFERENCE_8DC5598007B9FF03] , } , } ,);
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
