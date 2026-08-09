//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_028";
regexity::regex!(Native0, " \\A [+-]? \\d+ \\z ", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, " \\A [+-]? \\d+ \\z ", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, " \\A << ~? \\s* ' ", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, " \\A << ~? \\s* ' ", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, " ^ =head\\d\\s+VERSION\\b ", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, " ^ =head\\d\\s+VERSION\\b ", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "vl\\-list\\-\\>string\\s+\\'\\(\\d+\\s+\\d+\\s+\\d+\\s+\\d+\\s+\\d+\\s+",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "vl\\-list\\-\\>string\\s+\\'\\(\\d+\\s+\\d+\\s+\\d+\\s+\\d+\\s+\\d+\\s+",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "<w:fldChar\\s+?w:fldCharType=\"begin\"\\/>.+?\\b[Dd][Dd][Ee]\\b.+?<w:fldChar\\s+?w:fldCharType=\"end\"\\/>",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "<w:fldChar\\s+?w:fldCharType=\"begin\"\\/>.+?\\b[Dd][Dd][Ee]\\b.+?<w:fldChar\\s+?w:fldCharType=\"end\"\\/>",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "<w:fldChar\\s+?w:fldCharType=\"begin\"\\/>.{1,1000}?\\b[Dd][Dd][Ee][Aa][Uu][Tt][Oo]\\b.{1,1000}?<w:fldChar\\s+?w:fldCharType=\"end\"\\/>",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(
    Rust5,
    "<w:fldChar\\s+?w:fldCharType=\"begin\"\\/>.{1,1000}?\\b[Dd][Dd][Ee][Aa][Uu][Tt][Oo]\\b.{1,1000}?<w:fldChar\\s+?w:fldCharType=\"end\"\\/>",
    dialect = Rust
);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "Bearer\\s+(.+)$", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "Bearer\\s+(.+)$", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "Basic\\s+(.*)$", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "Basic\\s+(.*)$", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\.[^a-zA-Z]+$", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\.[^a-zA-Z]+$", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\?full_index=\\w+$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\?full_index=\\w+$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "lib/gcc/\\d+$", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "lib/gcc/\\d+$", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\n\\n=\\w+.+?\\n\\n=cut\\b.+?\\n+",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "\\n\\n=\\w+.+?\\n\\n=cut\\b.+?\\n+", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\nsize \\d+\\n?\\z", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\nsize \\d+\\n?\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, " [.] [^.]+ \\z", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, " [.] [^.]+ \\z", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "/facter/[^/]+\\.rb$", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "/facter/[^/]+\\.rb$", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, " [.] \\w+ \\z ", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, " [.] \\w+ \\z ", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "/[^\\/\\.]+\\.[^\\/\\.]+$", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "/[^\\/\\.]+\\.[^\\/\\.]+$", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "\\{[\\w\\x80-\\xFF]+\\}/?$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "\\{[\\w\\x80-\\xFF]+\\}/?$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "\\n\\/.{2,200}?\\bno_root_squash\\b",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "\\n\\/.{2,200}?\\bno_root_squash\\b",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\n\\/.{2,200}?\\binsecure\\b", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\n\\/.{2,200}?\\binsecure\\b", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "APETAGEX.{24}$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "APETAGEX.{24}$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "APETAGEX.{24}TAG.{125}$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "APETAGEX.{24}TAG.{125}$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "\\(\\s*(-?\\d+)\\s*\\)$", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "\\(\\s*(-?\\d+)\\s*\\)$", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "index\\.php.*$", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "index\\.php.*$", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "/-/archive/.*$", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "/-/archive/.*$", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(
    Native25,
    "ldap://[^/]*/([^\\?]+)\\?\\?(\\w+)\\?(.*)$",
    dialect = Pcre
);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(
    Rust25,
    "ldap://[^/]*/([^\\?]+)\\?\\?(\\w+)\\?(.*)$",
    dialect = Rust
);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "facade-.*\\.php$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "facade-.*\\.php$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "lib/tilt.*\\.rb$", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "lib/tilt.*\\.rb$", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\x13\\s*DDE\\b[^\\x14]+", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\x13\\s*DDE\\b[^\\x14]+", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "\\x13\\s*DDEAUTO\\b[^\\x14]+", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "\\x13\\s*DDEAUTO\\b[^\\x14]+", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    " [ ] at [ ] .* Config [.] pm [ ] line [ ] \\d+ [.] \\n? \\z",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    " [ ] at [ ] .* Config [.] pm [ ] line [ ] \\d+ [.] \\n? \\z",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "\\(.*\\)\\.\\([^\\.]\\{1,\\}\\)$", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "\\(.*\\)\\.\\([^\\.]\\{1,\\}\\)$", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 185usize,
        id: "c1f85772323b471e",
        pattern: " \\A [+-]? \\d+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils.pm",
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
        index: 181usize,
        id: "0cbfa15a9583d425",
        pattern: " \\A << ~? \\s* ' ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/RegularExpressions/ProhibitUnusedCapture.pm",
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
        index: 215usize,
        id: "777f92bc491b359e",
        pattern: " ^ =head\\d\\s+VERSION\\b ",
        engine: "Perl Regexp",
        url: "https://github.com/tokuhirom/Minilla/blob/422453438178b3cbbd5a8b9146e586ad6c2e74c5/lib/Module/BumpVersion.pm",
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
        index: 13896usize,
        id: "332fc0b0753d49f2",
        pattern: "vl\\-list\\-\\>string\\s+\\'\\(\\d+\\s+\\d+\\s+\\d+\\s+\\d+\\s+\\d+\\s+",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_autocad_lsp_malware.yar",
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
        index: 4482usize,
        id: "21a313bf209c453b",
        pattern: "<w:fldChar\\s+?w:fldCharType=\"begin\"\\/>.+?\\b[Dd][Dd][Ee]\\b.+?<w:fldChar\\s+?w:fldCharType=\"end\"\\/>",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_dde_in_office_docs.yar",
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
        index: 4483usize,
        id: "d0372f2799529fbd",
        pattern: "<w:fldChar\\s+?w:fldCharType=\"begin\"\\/>.{1,1000}?\\b[Dd][Dd][Ee][Aa][Uu][Tt][Oo]\\b.{1,1000}?<w:fldChar\\s+?w:fldCharType=\"end\"\\/>",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_dde_in_office_docs.yar",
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
        index: 4661usize,
        id: "d14d9fd351a01c5c",
        pattern: "Bearer\\s+(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Scheduler/SchedulerController.php",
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
        index: 4659usize,
        id: "ec30f0b594617c52",
        pattern: "Basic\\s+(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/webservice/dispatcher.php",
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
        index: 6681usize,
        id: "20aa3a068bb629ee",
        pattern: "\\.[^a-zA-Z]+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/version/parser.rb",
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
        index: 6938usize,
        id: "66fbe3b2daa472f7",
        pattern: "\\?full_index=\\w+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/patches.rb",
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
        index: 13510usize,
        id: "e107205ed4de5542",
        pattern: "lib/gcc/\\d+$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/extend/os/linux/keg_relocate.rb",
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
        index: 8086usize,
        id: "5bc740893971eda6",
        pattern: "\\n\\n=\\w+.+?\\n\\n=cut\\b.+?\\n+",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/MI-EUMM/inc/Module/Install.pm",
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
        index: 8101usize,
        id: "213e817376dd9940",
        pattern: "\\nsize \\d+\\n?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/github-linguist/linguist/blob/8c837ad4158385a01d394238e185592f6687ac20/lib/linguist/blob_helper.rb",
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
        index: 156usize,
        id: "5b5903cb6f9850aa",
        pattern: " [.] [^.]+ \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Utils/POD.pm",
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
        index: 3631usize,
        id: "8e1f42f8cfc9b3e4",
        pattern: "/facter/[^/]+\\.rb$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/util/rdoc/parser/puppet_parser_core.rb",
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
        index: 157usize,
        id: "19ed42fa0dd6ceb1",
        pattern: " [.] \\w+ \\z ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Modules/RequireFilenameMatchesPackage.pm",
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
        index: 3597usize,
        id: "f667eb674f197b44",
        pattern: "/[^\\/\\.]+\\.[^\\/\\.]+$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 8489usize,
        id: "35b8ec7f6ebaacf2",
        pattern: "\\{[\\w\\x80-\\xFF]+\\}/?$",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Routing/Matcher/UrlMatcher.php",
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
        index: 8081usize,
        id: "52ca15e61f08bb2f",
        pattern: "\\n\\/.{2,200}?\\bno_root_squash\\b",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/configured_vulns_ext_vars.yar",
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
        index: 8080usize,
        id: "be3567014bb1df09",
        pattern: "\\n\\/.{2,200}?\\binsecure\\b",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/configured_vulns_ext_vars.yar",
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
        index: 4589usize,
        id: "69c4890cfa40dec0",
        pattern: "APETAGEX.{24}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.apetag.php",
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
        index: 4590usize,
        id: "26de4760ceac20c6",
        pattern: "APETAGEX.{24}TAG.{125}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/ID3/module.tag.apetag.php",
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
        index: 6534usize,
        id: "0a632ef7564dfc64",
        pattern: "\\(\\s*(-?\\d+)\\s*\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/View/Compilers/Concerns/CompilesLoops.php",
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
        index: 13476usize,
        id: "02c296cf530a0fa9",
        pattern: "index\\.php.*$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/include/rcmail.php",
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
        index: 3585usize,
        id: "dd9672bbf7aa641f",
        pattern: "/-/archive/.*$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/livecheck/strategy/git.rb",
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
        index: 13507usize,
        id: "8335f473c44f4658",
        pattern: "ldap://[^/]*/([^\\?]+)\\?\\?(\\w+)\\?(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_ldap.php",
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
        index: 13264usize,
        id: "58a0ed071478a380",
        pattern: "facade-.*\\.php$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Cache/Console/ClearCommand.php",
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
        index: 13511usize,
        id: "be78ec64993e42ec",
        pattern: "lib/tilt.*\\.rb$",
        engine: "Ruby Onigmo",
        url: "https://github.com/sinatra/sinatra/blob/cb22afd7902b566b6eaba6c4ea89739494a65d12/lib/sinatra/base.rb",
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
        index: 8407usize,
        id: "225af0ea0d6020bb",
        pattern: "\\x13\\s*DDE\\b[^\\x14]+",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_dde_in_office_docs.yar",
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
        index: 8406usize,
        id: "a6911daa601976cc",
        pattern: "\\x13\\s*DDEAUTO\\b[^\\x14]+",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_dde_in_office_docs.yar",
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
        index: 151usize,
        id: "9ef84b354f058f09",
        pattern: " [ ] at [ ] .* Config [.] pm [ ] line [ ] \\d+ [.] \\n? \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Config.pm",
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
        index: 6492usize,
        id: "be9bf37770efea4a",
        pattern: "\\(.*\\)\\.\\([^\\.]\\{1,\\}\\)$",
        engine: "POSIX BRE (GNU sed)",
        url: "https://github.com/nvm-sh/nvm/blob/6798d1dbc99e879f36a7d2eb2231104dc7e78e77/nvm.sh",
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
    fn setup_rust_c1f85772323b471e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_C1F85772323B471E, GROUP_NAME, "count_rust_a_d_z_c1f85772323b471e")]
    #[bench::empty(args = (0usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c1f85772323b471e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c1f85772323b471e)]
    fn rust_c1f85772323b471e(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c1f85772323b471e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c1f85772323b471e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C1F85772323B471E,
        GROUP_NAME,
        "count_rust_a_d_z_c1f85772323b471e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c1f85772323b471e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c1f85772323b471e)]
    fn reference_c1f85772323b471e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c1f85772323b471e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0cbfa15a9583d425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0CBFA15A9583D425, GROUP_NAME, "count_rust_a_s_0cbfa15a9583d425")]
    #[bench::empty(args = (0usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0cbfa15a9583d425)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0cbfa15a9583d425)]
    fn rust_0cbfa15a9583d425(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0cbfa15a9583d425"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0cbfa15a9583d425(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0CBFA15A9583D425,
        GROUP_NAME,
        "count_rust_a_s_0cbfa15a9583d425"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0cbfa15a9583d425)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0cbfa15a9583d425)]
    fn reference_0cbfa15a9583d425(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0cbfa15a9583d425"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_777f92bc491b359e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_777F92BC491B359E,
        GROUP_NAME,
        "count_rust_head_d_s_version_777f92bc491b359e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_777f92bc491b359e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_777f92bc491b359e)]
    fn rust_777f92bc491b359e(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_777f92bc491b359e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_777f92bc491b359e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_777F92BC491B359E,
        GROUP_NAME,
        "count_rust_head_d_s_version_777f92bc491b359e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_777f92bc491b359e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_777f92bc491b359e)]
    fn reference_777f92bc491b359e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_777f92bc491b359e"
        );
        std::hint::black_box(result)
    }
    fn setup_native_332fc0b0753d49f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_332FC0B0753D49F2,
        GROUP_NAME,
        "count_pcre_vl_list_string_s_332fc0b0753d49f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::space_run(args = (8usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::alternating(args = (10usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_332fc0b0753d49f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_332fc0b0753d49f2)]
    fn native_332fc0b0753d49f2(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_332fc0b0753d49f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_332fc0b0753d49f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_332FC0B0753D49F2,
        GROUP_NAME,
        "count_rust_vl_list_string_s_332fc0b0753d49f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_332fc0b0753d49f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_332fc0b0753d49f2)]
    fn rust_332fc0b0753d49f2(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_332fc0b0753d49f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_332fc0b0753d49f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_332FC0B0753D49F2,
        GROUP_NAME,
        "count_rust_vl_list_string_s_332fc0b0753d49f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_332fc0b0753d49f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_332fc0b0753d49f2)]
    fn reference_332fc0b0753d49f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_332fc0b0753d49f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_21a313bf209c453b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_21A313BF209C453B,
        GROUP_NAME,
        "count_rust_w_fldchar_s_w_21a313bf209c453b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_21a313bf209c453b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_21a313bf209c453b)]
    fn rust_21a313bf209c453b(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_21a313bf209c453b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_21a313bf209c453b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_21A313BF209C453B,
        GROUP_NAME,
        "count_rust_w_fldchar_s_w_21a313bf209c453b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_21a313bf209c453b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_21a313bf209c453b)]
    fn reference_21a313bf209c453b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_21a313bf209c453b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0372f2799529fbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0372F2799529FBD,
        GROUP_NAME,
        "count_rust_w_fldchar_s_w_d0372f2799529fbd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0372f2799529fbd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0372f2799529fbd)]
    fn rust_d0372f2799529fbd(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0372f2799529fbd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0372f2799529fbd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0372F2799529FBD,
        GROUP_NAME,
        "count_rust_w_fldchar_s_w_d0372f2799529fbd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0372f2799529fbd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0372f2799529fbd)]
    fn reference_d0372f2799529fbd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0372f2799529fbd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d14d9fd351a01c5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D14D9FD351A01C5C,
        GROUP_NAME,
        "count_pcre_bearer_s_d14d9fd351a01c5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d14d9fd351a01c5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d14d9fd351a01c5c)]
    fn native_d14d9fd351a01c5c(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d14d9fd351a01c5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d14d9fd351a01c5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D14D9FD351A01C5C,
        GROUP_NAME,
        "count_rust_bearer_s_d14d9fd351a01c5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d14d9fd351a01c5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d14d9fd351a01c5c)]
    fn rust_d14d9fd351a01c5c(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d14d9fd351a01c5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d14d9fd351a01c5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D14D9FD351A01C5C,
        GROUP_NAME,
        "count_rust_bearer_s_d14d9fd351a01c5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d14d9fd351a01c5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d14d9fd351a01c5c)]
    fn reference_d14d9fd351a01c5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d14d9fd351a01c5c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ec30f0b594617c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_EC30F0B594617C52,
        GROUP_NAME,
        "count_pcre_basic_s_ec30f0b594617c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::space_run(args = (8usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::alternating(args = (10usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ec30f0b594617c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ec30f0b594617c52)]
    fn native_ec30f0b594617c52(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ec30f0b594617c52"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ec30f0b594617c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EC30F0B594617C52,
        GROUP_NAME,
        "count_rust_basic_s_ec30f0b594617c52"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ec30f0b594617c52)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ec30f0b594617c52)]
    fn rust_ec30f0b594617c52(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ec30f0b594617c52"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ec30f0b594617c52(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EC30F0B594617C52,
        GROUP_NAME,
        "count_rust_basic_s_ec30f0b594617c52"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ec30f0b594617c52)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ec30f0b594617c52)]
    fn reference_ec30f0b594617c52(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ec30f0b594617c52"
        );
        std::hint::black_box(result)
    }
    fn setup_native_20aa3a068bb629ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_20AA3A068BB629EE,
        GROUP_NAME,
        "count_pcre_a_za_z_20aa3a068bb629ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::zero_run(args = (7usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::space_run(args = (8usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::newline_run(args = (9usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::alternating(args = (10usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_20aa3a068bb629ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_20aa3a068bb629ee)]
    fn native_20aa3a068bb629ee(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_20aa3a068bb629ee"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_20aa3a068bb629ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_20AA3A068BB629EE,
        GROUP_NAME,
        "count_rust_a_za_z_20aa3a068bb629ee"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::space_run(args = (8usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::alternating(args = (10usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_20aa3a068bb629ee)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_20aa3a068bb629ee)]
    fn rust_20aa3a068bb629ee(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_20aa3a068bb629ee"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_20aa3a068bb629ee(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_20AA3A068BB629EE,
        GROUP_NAME,
        "count_rust_a_za_z_20aa3a068bb629ee"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_20aa3a068bb629ee)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_20aa3a068bb629ee)]
    fn reference_20aa3a068bb629ee(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_20aa3a068bb629ee"
        );
        std::hint::black_box(result)
    }
    fn setup_native_66fbe3b2daa472f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_66FBE3B2DAA472F7,
        GROUP_NAME,
        "count_pcre_full_index_w_66fbe3b2daa472f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::space_run(args = (8usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::alternating(args = (10usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_66fbe3b2daa472f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_66fbe3b2daa472f7)]
    fn native_66fbe3b2daa472f7(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_66fbe3b2daa472f7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_66fbe3b2daa472f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_66FBE3B2DAA472F7,
        GROUP_NAME,
        "count_rust_full_index_w_66fbe3b2daa472f7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_66fbe3b2daa472f7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_66fbe3b2daa472f7)]
    fn rust_66fbe3b2daa472f7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_66fbe3b2daa472f7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_66fbe3b2daa472f7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_66FBE3B2DAA472F7,
        GROUP_NAME,
        "count_rust_full_index_w_66fbe3b2daa472f7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_66fbe3b2daa472f7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_66fbe3b2daa472f7)]
    fn reference_66fbe3b2daa472f7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_66fbe3b2daa472f7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_e107205ed4de5542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_E107205ED4DE5542,
        GROUP_NAME,
        "count_pcre_lib_gcc_d_e107205ed4de5542"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_e107205ed4de5542)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_e107205ed4de5542)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_e107205ed4de5542)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_e107205ed4de5542)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_e107205ed4de5542)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_e107205ed4de5542)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_e107205ed4de5542)]
    #[bench::zero_run(args = (7usize), setup = setup_native_e107205ed4de5542)]
    #[bench::space_run(args = (8usize), setup = setup_native_e107205ed4de5542)]
    #[bench::newline_run(args = (9usize), setup = setup_native_e107205ed4de5542)]
    #[bench::alternating(args = (10usize), setup = setup_native_e107205ed4de5542)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_e107205ed4de5542)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_e107205ed4de5542)]
    fn native_e107205ed4de5542(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_e107205ed4de5542"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e107205ed4de5542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E107205ED4DE5542,
        GROUP_NAME,
        "count_rust_lib_gcc_d_e107205ed4de5542"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e107205ed4de5542)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e107205ed4de5542)]
    fn rust_e107205ed4de5542(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e107205ed4de5542"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e107205ed4de5542(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E107205ED4DE5542,
        GROUP_NAME,
        "count_rust_lib_gcc_d_e107205ed4de5542"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e107205ed4de5542)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e107205ed4de5542)]
    fn reference_e107205ed4de5542(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e107205ed4de5542"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5bc740893971eda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5BC740893971EDA6,
        GROUP_NAME,
        "count_rust_n_n_w_n_5bc740893971eda6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5bc740893971eda6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5bc740893971eda6)]
    fn rust_5bc740893971eda6(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5bc740893971eda6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5bc740893971eda6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5BC740893971EDA6,
        GROUP_NAME,
        "count_rust_n_n_w_n_5bc740893971eda6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5bc740893971eda6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5bc740893971eda6)]
    fn reference_5bc740893971eda6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5bc740893971eda6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_213e817376dd9940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_213E817376DD9940,
        GROUP_NAME,
        "count_rust_nsize_d_n_z_213e817376dd9940"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_213e817376dd9940)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_213e817376dd9940)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_213e817376dd9940)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_213e817376dd9940)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_213e817376dd9940)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_213e817376dd9940)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_213e817376dd9940)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_213e817376dd9940)]
    #[bench::space_run(args = (8usize), setup = setup_rust_213e817376dd9940)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_213e817376dd9940)]
    #[bench::alternating(args = (10usize), setup = setup_rust_213e817376dd9940)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_213e817376dd9940)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_213e817376dd9940)]
    fn rust_213e817376dd9940(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_213e817376dd9940"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_213e817376dd9940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_213E817376DD9940,
        GROUP_NAME,
        "count_rust_nsize_d_n_z_213e817376dd9940"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_213e817376dd9940)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_213e817376dd9940)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_213e817376dd9940)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_213e817376dd9940)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_213e817376dd9940)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_213e817376dd9940)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_213e817376dd9940)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_213e817376dd9940)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_213e817376dd9940)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_213e817376dd9940)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_213e817376dd9940)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_213e817376dd9940)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_213e817376dd9940)]
    fn reference_213e817376dd9940(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_213e817376dd9940"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5b5903cb6f9850aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5B5903CB6F9850AA, GROUP_NAME, "count_rust_z_5b5903cb6f9850aa")]
    #[bench::empty(args = (0usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5b5903cb6f9850aa)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5b5903cb6f9850aa)]
    fn rust_5b5903cb6f9850aa(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5b5903cb6f9850aa"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5b5903cb6f9850aa(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5B5903CB6F9850AA,
        GROUP_NAME,
        "count_rust_z_5b5903cb6f9850aa"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5b5903cb6f9850aa)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5b5903cb6f9850aa)]
    fn reference_5b5903cb6f9850aa(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5b5903cb6f9850aa"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8e1f42f8cfc9b3e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8E1F42F8CFC9B3E4,
        GROUP_NAME,
        "count_pcre_facter_rb_8e1f42f8cfc9b3e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::space_run(args = (8usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::alternating(args = (10usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8e1f42f8cfc9b3e4)]
    fn native_8e1f42f8cfc9b3e4(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8e1f42f8cfc9b3e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e1f42f8cfc9b3e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E1F42F8CFC9B3E4,
        GROUP_NAME,
        "count_rust_facter_rb_8e1f42f8cfc9b3e4"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e1f42f8cfc9b3e4)]
    fn rust_8e1f42f8cfc9b3e4(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e1f42f8cfc9b3e4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e1f42f8cfc9b3e4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E1F42F8CFC9B3E4,
        GROUP_NAME,
        "count_rust_facter_rb_8e1f42f8cfc9b3e4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e1f42f8cfc9b3e4)]
    fn reference_8e1f42f8cfc9b3e4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e1f42f8cfc9b3e4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_19ed42fa0dd6ceb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_19ED42FA0DD6CEB1, GROUP_NAME, "count_rust_w_z_19ed42fa0dd6ceb1")]
    #[bench::empty(args = (0usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_19ed42fa0dd6ceb1)]
    fn rust_19ed42fa0dd6ceb1(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_19ed42fa0dd6ceb1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_19ed42fa0dd6ceb1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_19ED42FA0DD6CEB1,
        GROUP_NAME,
        "count_rust_w_z_19ed42fa0dd6ceb1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_19ed42fa0dd6ceb1)]
    fn reference_19ed42fa0dd6ceb1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_19ed42fa0dd6ceb1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f667eb674f197b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F667EB674F197B44,
        GROUP_NAME,
        "count_pcre_pattern_f667eb674f197b44"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f667eb674f197b44)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f667eb674f197b44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f667eb674f197b44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f667eb674f197b44)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f667eb674f197b44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f667eb674f197b44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f667eb674f197b44)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f667eb674f197b44)]
    #[bench::space_run(args = (8usize), setup = setup_native_f667eb674f197b44)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f667eb674f197b44)]
    #[bench::alternating(args = (10usize), setup = setup_native_f667eb674f197b44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f667eb674f197b44)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f667eb674f197b44)]
    fn native_f667eb674f197b44(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f667eb674f197b44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f667eb674f197b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F667EB674F197B44,
        GROUP_NAME,
        "count_rust_pattern_f667eb674f197b44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f667eb674f197b44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f667eb674f197b44)]
    fn rust_f667eb674f197b44(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f667eb674f197b44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f667eb674f197b44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F667EB674F197B44,
        GROUP_NAME,
        "count_rust_pattern_f667eb674f197b44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f667eb674f197b44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f667eb674f197b44)]
    fn reference_f667eb674f197b44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f667eb674f197b44"
        );
        std::hint::black_box(result)
    }
    fn setup_native_35b8ec7f6ebaacf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_35B8EC7F6EBAACF2,
        GROUP_NAME,
        "count_pcre_w_x80_xff_35b8ec7f6ebaacf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::space_run(args = (8usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::alternating(args = (10usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_35b8ec7f6ebaacf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_35b8ec7f6ebaacf2)]
    fn native_35b8ec7f6ebaacf2(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_35b8ec7f6ebaacf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_35b8ec7f6ebaacf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_35B8EC7F6EBAACF2,
        GROUP_NAME,
        "count_rust_w_x80_xff_35b8ec7f6ebaacf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_35b8ec7f6ebaacf2)]
    fn rust_35b8ec7f6ebaacf2(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_35b8ec7f6ebaacf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_35b8ec7f6ebaacf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_35B8EC7F6EBAACF2,
        GROUP_NAME,
        "count_rust_w_x80_xff_35b8ec7f6ebaacf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_35b8ec7f6ebaacf2)]
    fn reference_35b8ec7f6ebaacf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_35b8ec7f6ebaacf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52ca15e61f08bb2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_52CA15E61F08BB2F,
        GROUP_NAME,
        "count_rust_n_2_200_bno_52ca15e61f08bb2f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52ca15e61f08bb2f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52ca15e61f08bb2f)]
    fn rust_52ca15e61f08bb2f(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52ca15e61f08bb2f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52ca15e61f08bb2f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52CA15E61F08BB2F,
        GROUP_NAME,
        "count_rust_n_2_200_bno_52ca15e61f08bb2f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52ca15e61f08bb2f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52ca15e61f08bb2f)]
    fn reference_52ca15e61f08bb2f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52ca15e61f08bb2f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be3567014bb1df09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE3567014BB1DF09,
        GROUP_NAME,
        "count_rust_n_2_200_binsecure_be3567014bb1df09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be3567014bb1df09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be3567014bb1df09)]
    fn rust_be3567014bb1df09(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be3567014bb1df09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be3567014bb1df09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE3567014BB1DF09,
        GROUP_NAME,
        "count_rust_n_2_200_binsecure_be3567014bb1df09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be3567014bb1df09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be3567014bb1df09)]
    fn reference_be3567014bb1df09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be3567014bb1df09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_69c4890cfa40dec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_69C4890CFA40DEC0,
        GROUP_NAME,
        "count_pcre_apetagex_24_69c4890cfa40dec0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::space_run(args = (8usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::alternating(args = (10usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_69c4890cfa40dec0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_69c4890cfa40dec0)]
    fn native_69c4890cfa40dec0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_69c4890cfa40dec0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69c4890cfa40dec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69C4890CFA40DEC0,
        GROUP_NAME,
        "count_rust_apetagex_24_69c4890cfa40dec0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69c4890cfa40dec0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69c4890cfa40dec0)]
    fn rust_69c4890cfa40dec0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69c4890cfa40dec0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69c4890cfa40dec0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69C4890CFA40DEC0,
        GROUP_NAME,
        "count_rust_apetagex_24_69c4890cfa40dec0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69c4890cfa40dec0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69c4890cfa40dec0)]
    fn reference_69c4890cfa40dec0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69c4890cfa40dec0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_26de4760ceac20c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_26DE4760CEAC20C6,
        GROUP_NAME,
        "count_pcre_apetagex_24_tag_125_26de4760ceac20c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::space_run(args = (8usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::alternating(args = (10usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_26de4760ceac20c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_26de4760ceac20c6)]
    fn native_26de4760ceac20c6(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_26de4760ceac20c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26de4760ceac20c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_26DE4760CEAC20C6,
        GROUP_NAME,
        "count_rust_apetagex_24_tag_125_26de4760ceac20c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26de4760ceac20c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26de4760ceac20c6)]
    fn rust_26de4760ceac20c6(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26de4760ceac20c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26de4760ceac20c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26DE4760CEAC20C6,
        GROUP_NAME,
        "count_rust_apetagex_24_tag_125_26de4760ceac20c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26de4760ceac20c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26de4760ceac20c6)]
    fn reference_26de4760ceac20c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26de4760ceac20c6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a632ef7564dfc64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A632EF7564DFC64,
        GROUP_NAME,
        "count_pcre_s_d_s_0a632ef7564dfc64"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a632ef7564dfc64)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a632ef7564dfc64)]
    fn native_0a632ef7564dfc64(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a632ef7564dfc64"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a632ef7564dfc64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0A632EF7564DFC64, GROUP_NAME, "count_rust_s_d_s_0a632ef7564dfc64")]
    #[bench::empty(args = (0usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a632ef7564dfc64)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a632ef7564dfc64)]
    fn rust_0a632ef7564dfc64(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a632ef7564dfc64"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a632ef7564dfc64(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A632EF7564DFC64,
        GROUP_NAME,
        "count_rust_s_d_s_0a632ef7564dfc64"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a632ef7564dfc64)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a632ef7564dfc64)]
    fn reference_0a632ef7564dfc64(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a632ef7564dfc64"
        );
        std::hint::black_box(result)
    }
    fn setup_native_02c296cf530a0fa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_02C296CF530A0FA9,
        GROUP_NAME,
        "count_pcre_index_php_02c296cf530a0fa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::space_run(args = (8usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::alternating(args = (10usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_02c296cf530a0fa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_02c296cf530a0fa9)]
    fn native_02c296cf530a0fa9(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_02c296cf530a0fa9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_02c296cf530a0fa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_02C296CF530A0FA9,
        GROUP_NAME,
        "count_rust_index_php_02c296cf530a0fa9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_02c296cf530a0fa9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_02c296cf530a0fa9)]
    fn rust_02c296cf530a0fa9(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_02c296cf530a0fa9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_02c296cf530a0fa9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_02C296CF530A0FA9,
        GROUP_NAME,
        "count_rust_index_php_02c296cf530a0fa9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_02c296cf530a0fa9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_02c296cf530a0fa9)]
    fn reference_02c296cf530a0fa9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_02c296cf530a0fa9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dd9672bbf7aa641f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DD9672BBF7AA641F,
        GROUP_NAME,
        "count_pcre_archive_dd9672bbf7aa641f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::space_run(args = (8usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::alternating(args = (10usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dd9672bbf7aa641f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dd9672bbf7aa641f)]
    fn native_dd9672bbf7aa641f(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dd9672bbf7aa641f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dd9672bbf7aa641f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DD9672BBF7AA641F,
        GROUP_NAME,
        "count_rust_archive_dd9672bbf7aa641f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dd9672bbf7aa641f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dd9672bbf7aa641f)]
    fn rust_dd9672bbf7aa641f(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dd9672bbf7aa641f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dd9672bbf7aa641f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DD9672BBF7AA641F,
        GROUP_NAME,
        "count_rust_archive_dd9672bbf7aa641f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dd9672bbf7aa641f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dd9672bbf7aa641f)]
    fn reference_dd9672bbf7aa641f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dd9672bbf7aa641f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8335f473c44f4658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8335F473C44F4658,
        GROUP_NAME,
        "count_pcre_ldap_w_8335f473c44f4658"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8335f473c44f4658)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8335f473c44f4658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8335f473c44f4658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8335f473c44f4658)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8335f473c44f4658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8335f473c44f4658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8335f473c44f4658)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8335f473c44f4658)]
    #[bench::space_run(args = (8usize), setup = setup_native_8335f473c44f4658)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8335f473c44f4658)]
    #[bench::alternating(args = (10usize), setup = setup_native_8335f473c44f4658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8335f473c44f4658)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8335f473c44f4658)]
    fn native_8335f473c44f4658(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8335f473c44f4658"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8335f473c44f4658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8335F473C44F4658,
        GROUP_NAME,
        "count_rust_ldap_w_8335f473c44f4658"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8335f473c44f4658)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8335f473c44f4658)]
    fn rust_8335f473c44f4658(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8335f473c44f4658"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8335f473c44f4658(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8335F473C44F4658,
        GROUP_NAME,
        "count_rust_ldap_w_8335f473c44f4658"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8335f473c44f4658)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8335f473c44f4658)]
    fn reference_8335f473c44f4658(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8335f473c44f4658"
        );
        std::hint::black_box(result)
    }
    fn setup_native_58a0ed071478a380(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_58A0ED071478A380,
        GROUP_NAME,
        "count_pcre_facade_php_58a0ed071478a380"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_58a0ed071478a380)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_58a0ed071478a380)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_58a0ed071478a380)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_58a0ed071478a380)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_58a0ed071478a380)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_58a0ed071478a380)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_58a0ed071478a380)]
    #[bench::zero_run(args = (7usize), setup = setup_native_58a0ed071478a380)]
    #[bench::space_run(args = (8usize), setup = setup_native_58a0ed071478a380)]
    #[bench::newline_run(args = (9usize), setup = setup_native_58a0ed071478a380)]
    #[bench::alternating(args = (10usize), setup = setup_native_58a0ed071478a380)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_58a0ed071478a380)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_58a0ed071478a380)]
    fn native_58a0ed071478a380(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_58a0ed071478a380"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_58a0ed071478a380(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_58A0ED071478A380,
        GROUP_NAME,
        "count_rust_facade_php_58a0ed071478a380"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::space_run(args = (8usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::alternating(args = (10usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_58a0ed071478a380)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_58a0ed071478a380)]
    fn rust_58a0ed071478a380(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_58a0ed071478a380"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_58a0ed071478a380(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_58A0ED071478A380,
        GROUP_NAME,
        "count_rust_facade_php_58a0ed071478a380"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_58a0ed071478a380)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_58a0ed071478a380)]
    fn reference_58a0ed071478a380(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_58a0ed071478a380"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be78ec64993e42ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE78EC64993E42EC,
        GROUP_NAME,
        "count_pcre_lib_tilt_rb_be78ec64993e42ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::space_run(args = (8usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::alternating(args = (10usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be78ec64993e42ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be78ec64993e42ec)]
    fn native_be78ec64993e42ec(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be78ec64993e42ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be78ec64993e42ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE78EC64993E42EC,
        GROUP_NAME,
        "count_rust_lib_tilt_rb_be78ec64993e42ec"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be78ec64993e42ec)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be78ec64993e42ec)]
    fn rust_be78ec64993e42ec(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be78ec64993e42ec"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be78ec64993e42ec(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE78EC64993E42EC,
        GROUP_NAME,
        "count_rust_lib_tilt_rb_be78ec64993e42ec"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be78ec64993e42ec)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be78ec64993e42ec)]
    fn reference_be78ec64993e42ec(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be78ec64993e42ec"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_225af0ea0d6020bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_225AF0EA0D6020BB,
        GROUP_NAME,
        "count_rust_x13_s_dde_b_225af0ea0d6020bb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_225af0ea0d6020bb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_225af0ea0d6020bb)]
    fn rust_225af0ea0d6020bb(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_225af0ea0d6020bb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_225af0ea0d6020bb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_225AF0EA0D6020BB,
        GROUP_NAME,
        "count_rust_x13_s_dde_b_225af0ea0d6020bb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_225af0ea0d6020bb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_225af0ea0d6020bb)]
    fn reference_225af0ea0d6020bb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_225af0ea0d6020bb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6911daa601976cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6911DAA601976CC,
        GROUP_NAME,
        "count_rust_x13_s_ddeauto_b_a6911daa601976cc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6911daa601976cc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6911daa601976cc)]
    fn rust_a6911daa601976cc(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6911daa601976cc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6911daa601976cc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6911DAA601976CC,
        GROUP_NAME,
        "count_rust_x13_s_ddeauto_b_a6911daa601976cc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6911daa601976cc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6911daa601976cc)]
    fn reference_a6911daa601976cc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6911daa601976cc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9ef84b354f058f09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9EF84B354F058F09,
        GROUP_NAME,
        "count_rust_at_config_pm_line_9ef84b354f058f09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9ef84b354f058f09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9ef84b354f058f09)]
    fn rust_9ef84b354f058f09(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9ef84b354f058f09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9ef84b354f058f09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9EF84B354F058F09,
        GROUP_NAME,
        "count_rust_at_config_pm_line_9ef84b354f058f09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9ef84b354f058f09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9ef84b354f058f09)]
    fn reference_9ef84b354f058f09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9ef84b354f058f09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be9bf37770efea4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_BE9BF37770EFEA4A, GROUP_NAME, "count_pcre_1_be9bf37770efea4a")]
    #[bench::empty(args = (0usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::space_run(args = (8usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::alternating(args = (10usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be9bf37770efea4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be9bf37770efea4a)]
    fn native_be9bf37770efea4a(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be9bf37770efea4a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be9bf37770efea4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_BE9BF37770EFEA4A, GROUP_NAME, "count_rust_1_be9bf37770efea4a")]
    #[bench::empty(args = (0usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be9bf37770efea4a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be9bf37770efea4a)]
    fn rust_be9bf37770efea4a(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be9bf37770efea4a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be9bf37770efea4a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE9BF37770EFEA4A,
        GROUP_NAME,
        "count_rust_1_be9bf37770efea4a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be9bf37770efea4a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be9bf37770efea4a)]
    fn reference_be9bf37770efea4a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be9bf37770efea4a"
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
                criterion::BenchmarkId::new(RUST_C1F85772323B471E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c1f85772323b471e(regime);
                    bencher.iter(|| rust_c1f85772323b471e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C1F85772323B471E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c1f85772323b471e(regime);
                    bencher.iter(|| reference_c1f85772323b471e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0CBFA15A9583D425.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0cbfa15a9583d425(regime);
                    bencher.iter(|| rust_0cbfa15a9583d425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0CBFA15A9583D425.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0cbfa15a9583d425(regime);
                    bencher.iter(|| reference_0cbfa15a9583d425(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_777F92BC491B359E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_777f92bc491b359e(regime);
                    bencher.iter(|| rust_777f92bc491b359e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_777F92BC491B359E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_777f92bc491b359e(regime);
                    bencher.iter(|| reference_777f92bc491b359e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_332FC0B0753D49F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_332fc0b0753d49f2(regime);
                    bencher.iter(|| native_332fc0b0753d49f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_332FC0B0753D49F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_332fc0b0753d49f2(regime);
                    bencher.iter(|| rust_332fc0b0753d49f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_332FC0B0753D49F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_332fc0b0753d49f2(regime);
                    bencher.iter(|| reference_332fc0b0753d49f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_21A313BF209C453B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_21a313bf209c453b(regime);
                    bencher.iter(|| rust_21a313bf209c453b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_21A313BF209C453B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_21a313bf209c453b(regime);
                    bencher.iter(|| reference_21a313bf209c453b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0372F2799529FBD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0372f2799529fbd(regime);
                    bencher.iter(|| rust_d0372f2799529fbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0372F2799529FBD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0372f2799529fbd(regime);
                    bencher.iter(|| reference_d0372f2799529fbd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D14D9FD351A01C5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d14d9fd351a01c5c(regime);
                    bencher.iter(|| native_d14d9fd351a01c5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D14D9FD351A01C5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d14d9fd351a01c5c(regime);
                    bencher.iter(|| rust_d14d9fd351a01c5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D14D9FD351A01C5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d14d9fd351a01c5c(regime);
                    bencher.iter(|| reference_d14d9fd351a01c5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_EC30F0B594617C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ec30f0b594617c52(regime);
                    bencher.iter(|| native_ec30f0b594617c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EC30F0B594617C52.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ec30f0b594617c52(regime);
                    bencher.iter(|| rust_ec30f0b594617c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EC30F0B594617C52.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ec30f0b594617c52(regime);
                    bencher.iter(|| reference_ec30f0b594617c52(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_20AA3A068BB629EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_20aa3a068bb629ee(regime);
                    bencher.iter(|| native_20aa3a068bb629ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_20AA3A068BB629EE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_20aa3a068bb629ee(regime);
                    bencher.iter(|| rust_20aa3a068bb629ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_20AA3A068BB629EE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_20aa3a068bb629ee(regime);
                    bencher.iter(|| reference_20aa3a068bb629ee(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_66FBE3B2DAA472F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_66fbe3b2daa472f7(regime);
                    bencher.iter(|| native_66fbe3b2daa472f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_66FBE3B2DAA472F7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_66fbe3b2daa472f7(regime);
                    bencher.iter(|| rust_66fbe3b2daa472f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_66FBE3B2DAA472F7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_66fbe3b2daa472f7(regime);
                    bencher.iter(|| reference_66fbe3b2daa472f7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_E107205ED4DE5542.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_e107205ed4de5542(regime);
                    bencher.iter(|| native_e107205ed4de5542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E107205ED4DE5542.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e107205ed4de5542(regime);
                    bencher.iter(|| rust_e107205ed4de5542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E107205ED4DE5542.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e107205ed4de5542(regime);
                    bencher.iter(|| reference_e107205ed4de5542(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5BC740893971EDA6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5bc740893971eda6(regime);
                    bencher.iter(|| rust_5bc740893971eda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5BC740893971EDA6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5bc740893971eda6(regime);
                    bencher.iter(|| reference_5bc740893971eda6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_213E817376DD9940.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_213e817376dd9940(regime);
                    bencher.iter(|| rust_213e817376dd9940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_213E817376DD9940.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_213e817376dd9940(regime);
                    bencher.iter(|| reference_213e817376dd9940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5B5903CB6F9850AA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5b5903cb6f9850aa(regime);
                    bencher.iter(|| rust_5b5903cb6f9850aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5B5903CB6F9850AA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5b5903cb6f9850aa(regime);
                    bencher.iter(|| reference_5b5903cb6f9850aa(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8E1F42F8CFC9B3E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8e1f42f8cfc9b3e4(regime);
                    bencher.iter(|| native_8e1f42f8cfc9b3e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E1F42F8CFC9B3E4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e1f42f8cfc9b3e4(regime);
                    bencher.iter(|| rust_8e1f42f8cfc9b3e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E1F42F8CFC9B3E4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e1f42f8cfc9b3e4(regime);
                    bencher.iter(|| reference_8e1f42f8cfc9b3e4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_19ED42FA0DD6CEB1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_19ed42fa0dd6ceb1(regime);
                    bencher.iter(|| rust_19ed42fa0dd6ceb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_19ED42FA0DD6CEB1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_19ed42fa0dd6ceb1(regime);
                    bencher.iter(|| reference_19ed42fa0dd6ceb1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F667EB674F197B44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f667eb674f197b44(regime);
                    bencher.iter(|| native_f667eb674f197b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F667EB674F197B44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f667eb674f197b44(regime);
                    bencher.iter(|| rust_f667eb674f197b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F667EB674F197B44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f667eb674f197b44(regime);
                    bencher.iter(|| reference_f667eb674f197b44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_35B8EC7F6EBAACF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_35b8ec7f6ebaacf2(regime);
                    bencher.iter(|| native_35b8ec7f6ebaacf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_35B8EC7F6EBAACF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_35b8ec7f6ebaacf2(regime);
                    bencher.iter(|| rust_35b8ec7f6ebaacf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_35B8EC7F6EBAACF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_35b8ec7f6ebaacf2(regime);
                    bencher.iter(|| reference_35b8ec7f6ebaacf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52CA15E61F08BB2F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52ca15e61f08bb2f(regime);
                    bencher.iter(|| rust_52ca15e61f08bb2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52CA15E61F08BB2F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52ca15e61f08bb2f(regime);
                    bencher.iter(|| reference_52ca15e61f08bb2f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE3567014BB1DF09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be3567014bb1df09(regime);
                    bencher.iter(|| rust_be3567014bb1df09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE3567014BB1DF09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be3567014bb1df09(regime);
                    bencher.iter(|| reference_be3567014bb1df09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_69C4890CFA40DEC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_69c4890cfa40dec0(regime);
                    bencher.iter(|| native_69c4890cfa40dec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69C4890CFA40DEC0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69c4890cfa40dec0(regime);
                    bencher.iter(|| rust_69c4890cfa40dec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69C4890CFA40DEC0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69c4890cfa40dec0(regime);
                    bencher.iter(|| reference_69c4890cfa40dec0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_26DE4760CEAC20C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_26de4760ceac20c6(regime);
                    bencher.iter(|| native_26de4760ceac20c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26DE4760CEAC20C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26de4760ceac20c6(regime);
                    bencher.iter(|| rust_26de4760ceac20c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26DE4760CEAC20C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26de4760ceac20c6(regime);
                    bencher.iter(|| reference_26de4760ceac20c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A632EF7564DFC64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a632ef7564dfc64(regime);
                    bencher.iter(|| native_0a632ef7564dfc64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A632EF7564DFC64.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a632ef7564dfc64(regime);
                    bencher.iter(|| rust_0a632ef7564dfc64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A632EF7564DFC64.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a632ef7564dfc64(regime);
                    bencher.iter(|| reference_0a632ef7564dfc64(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_02C296CF530A0FA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_02c296cf530a0fa9(regime);
                    bencher.iter(|| native_02c296cf530a0fa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_02C296CF530A0FA9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_02c296cf530a0fa9(regime);
                    bencher.iter(|| rust_02c296cf530a0fa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_02C296CF530A0FA9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_02c296cf530a0fa9(regime);
                    bencher.iter(|| reference_02c296cf530a0fa9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DD9672BBF7AA641F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dd9672bbf7aa641f(regime);
                    bencher.iter(|| native_dd9672bbf7aa641f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DD9672BBF7AA641F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dd9672bbf7aa641f(regime);
                    bencher.iter(|| rust_dd9672bbf7aa641f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DD9672BBF7AA641F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dd9672bbf7aa641f(regime);
                    bencher.iter(|| reference_dd9672bbf7aa641f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8335F473C44F4658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8335f473c44f4658(regime);
                    bencher.iter(|| native_8335f473c44f4658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8335F473C44F4658.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8335f473c44f4658(regime);
                    bencher.iter(|| rust_8335f473c44f4658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8335F473C44F4658.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8335f473c44f4658(regime);
                    bencher.iter(|| reference_8335f473c44f4658(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_58A0ED071478A380.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_58a0ed071478a380(regime);
                    bencher.iter(|| native_58a0ed071478a380(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_58A0ED071478A380.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_58a0ed071478a380(regime);
                    bencher.iter(|| rust_58a0ed071478a380(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_58A0ED071478A380.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_58a0ed071478a380(regime);
                    bencher.iter(|| reference_58a0ed071478a380(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE78EC64993E42EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be78ec64993e42ec(regime);
                    bencher.iter(|| native_be78ec64993e42ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE78EC64993E42EC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be78ec64993e42ec(regime);
                    bencher.iter(|| rust_be78ec64993e42ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE78EC64993E42EC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be78ec64993e42ec(regime);
                    bencher.iter(|| reference_be78ec64993e42ec(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_225AF0EA0D6020BB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_225af0ea0d6020bb(regime);
                    bencher.iter(|| rust_225af0ea0d6020bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_225AF0EA0D6020BB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_225af0ea0d6020bb(regime);
                    bencher.iter(|| reference_225af0ea0d6020bb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6911DAA601976CC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6911daa601976cc(regime);
                    bencher.iter(|| rust_a6911daa601976cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6911DAA601976CC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6911daa601976cc(regime);
                    bencher.iter(|| reference_a6911daa601976cc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9EF84B354F058F09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9ef84b354f058f09(regime);
                    bencher.iter(|| rust_9ef84b354f058f09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9EF84B354F058F09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9ef84b354f058f09(regime);
                    bencher.iter(|| reference_9ef84b354f058f09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE9BF37770EFEA4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be9bf37770efea4a(regime);
                    bencher.iter(|| native_be9bf37770efea4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE9BF37770EFEA4A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be9bf37770efea4a(regime);
                    bencher.iter(|| rust_be9bf37770efea4a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE9BF37770EFEA4A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be9bf37770efea4a(regime);
                    bencher.iter(|| reference_be9bf37770efea4a(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_C1F85772323B471E , REFERENCE_C1F85772323B471E , RUST_0CBFA15A9583D425 , REFERENCE_0CBFA15A9583D425 , RUST_777F92BC491B359E , REFERENCE_777F92BC491B359E , NATIVE_332FC0B0753D49F2 , RUST_332FC0B0753D49F2 , REFERENCE_332FC0B0753D49F2 , RUST_21A313BF209C453B , REFERENCE_21A313BF209C453B , RUST_D0372F2799529FBD , REFERENCE_D0372F2799529FBD , NATIVE_D14D9FD351A01C5C , RUST_D14D9FD351A01C5C , REFERENCE_D14D9FD351A01C5C , NATIVE_EC30F0B594617C52 , RUST_EC30F0B594617C52 , REFERENCE_EC30F0B594617C52 , NATIVE_20AA3A068BB629EE , RUST_20AA3A068BB629EE , REFERENCE_20AA3A068BB629EE , NATIVE_66FBE3B2DAA472F7 , RUST_66FBE3B2DAA472F7 , REFERENCE_66FBE3B2DAA472F7 , NATIVE_E107205ED4DE5542 , RUST_E107205ED4DE5542 , REFERENCE_E107205ED4DE5542 , RUST_5BC740893971EDA6 , REFERENCE_5BC740893971EDA6 , RUST_213E817376DD9940 , REFERENCE_213E817376DD9940 , RUST_5B5903CB6F9850AA , REFERENCE_5B5903CB6F9850AA , NATIVE_8E1F42F8CFC9B3E4 , RUST_8E1F42F8CFC9B3E4 , REFERENCE_8E1F42F8CFC9B3E4 , RUST_19ED42FA0DD6CEB1 , REFERENCE_19ED42FA0DD6CEB1 , NATIVE_F667EB674F197B44 , RUST_F667EB674F197B44 , REFERENCE_F667EB674F197B44 , NATIVE_35B8EC7F6EBAACF2 , RUST_35B8EC7F6EBAACF2 , REFERENCE_35B8EC7F6EBAACF2 , RUST_52CA15E61F08BB2F , REFERENCE_52CA15E61F08BB2F , RUST_BE3567014BB1DF09 , REFERENCE_BE3567014BB1DF09 , NATIVE_69C4890CFA40DEC0 , RUST_69C4890CFA40DEC0 , REFERENCE_69C4890CFA40DEC0 , NATIVE_26DE4760CEAC20C6 , RUST_26DE4760CEAC20C6 , REFERENCE_26DE4760CEAC20C6 , NATIVE_0A632EF7564DFC64 , RUST_0A632EF7564DFC64 , REFERENCE_0A632EF7564DFC64 , NATIVE_02C296CF530A0FA9 , RUST_02C296CF530A0FA9 , REFERENCE_02C296CF530A0FA9 , NATIVE_DD9672BBF7AA641F , RUST_DD9672BBF7AA641F , REFERENCE_DD9672BBF7AA641F , NATIVE_8335F473C44F4658 , RUST_8335F473C44F4658 , REFERENCE_8335F473C44F4658 , NATIVE_58A0ED071478A380 , RUST_58A0ED071478A380 , REFERENCE_58A0ED071478A380 , NATIVE_BE78EC64993E42EC , RUST_BE78EC64993E42EC , REFERENCE_BE78EC64993E42EC , RUST_225AF0EA0D6020BB , REFERENCE_225AF0EA0D6020BB , RUST_A6911DAA601976CC , REFERENCE_A6911DAA601976CC , RUST_9EF84B354F058F09 , REFERENCE_9EF84B354F058F09 , NATIVE_BE9BF37770EFEA4A , RUST_BE9BF37770EFEA4A , REFERENCE_BE9BF37770EFEA4A] , } , } ,);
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
