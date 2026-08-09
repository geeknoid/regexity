//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_004";
regexity::regex!(Native0, "\\%u([0-9A-F]{4,4})", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "\\%u([0-9A-F]{4,4})", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\=([0-9a-f]{2})", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\=([0-9a-f]{2})", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "%(?:([0-9A-F]{2}))", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "%(?:([0-9A-F]{2}))", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "\\\\([0-7]{3})", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "\\\\([0-7]{3})", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "%([0-9a-fA-F]{2})", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "%([0-9a-fA-F]{2})", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "youtu\\.be/([a-zA-Z0-9_-]{11})", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "youtu\\.be/([a-zA-Z0-9_-]{11})", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "OmniWeb/([0-9]{1,3})", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "OmniWeb/([0-9]{1,3})", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "=([0-9A-F]{2})", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "=([0-9A-F]{2})", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "%([0-9A-Fa-f]{2})", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "%([0-9A-Fa-f]{2})", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\n([\\x09\\x20]*)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\n([\\x09\\x20]*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "Chrome/([0-9.]*)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "Chrome/([0-9.]*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "Safari/([0-9]*)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "Safari/([0-9]*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\n>([>]*)From ", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\n>([>]*)From ", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "ISO8859([0-9]{0,2})", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "ISO8859([0-9]{0,2})", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "PDA; (PalmOS)/sony/model ([a-z]+)/Revision",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "PDA; (PalmOS)/sony/model ([a-z]+)/Revision",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "&amp;#[Xx](0*[1-9A-Fa-f][0-9A-Fa-f]{0,5});",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(
    Rust15,
    "&amp;#[Xx](0*[1-9A-Fa-f][0-9A-Fa-f]{0,5});",
    dialect = Rust
);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "width=[\"']([0-9]+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "width=[\"']([0-9]+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "Lenovo[_\\-]([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "Lenovo[_\\-]([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    " fetchpriority=[\"']([A-Za-z]+)[\"']",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    " fetchpriority=[\"']([A-Za-z]+)[\"']",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, " width=[\"']([0-9]+)[\"']", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, " width=[\"']([0-9]+)[\"']", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, " loading=[\"']([A-Za-z]+)[\"']", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, " loading=[\"']([A-Za-z]+)[\"']", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, " height=[\"']([0-9]+)[\"']", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, " height=[\"']([0-9]+)[\"']", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, " decoding=[\"']([A-Za-z]+)[\"']", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, " decoding=[\"']([A-Za-z]+)[\"']", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "&#[Xx]([0-9A-Fa-f]+);", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "&#[Xx]([0-9A-Fa-f]+);", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "03010[0,1][0-9a-fA-F]{308,310}2500",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "03010[0,1][0-9a-fA-F]{308,310}2500", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "03010[0,1][0-9a-fA-F]{108}00", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "03010[0,1][0-9a-fA-F]{108}00", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "[*][a-zA-Z][a-zA-Z0-9]*", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "[*][a-zA-Z][a-zA-Z0-9]*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\\\A[a-z][a-z0-9_]*\\\\z", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\\\A[a-z][a-z0-9_]*\\\\z", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "Softbank/[12]\\.0/([A-Za-z0-9]+)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "Softbank/[12]\\.0/([A-Za-z0-9]+)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Black[Bb]erry([0-9]+)", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Black[Bb]erry([0-9]+)", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "Black[Bb]erry ([0-9]+);", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "Black[Bb]erry ([0-9]+);", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "[1][.][0-9][.][0-9]+", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "[1][.][0-9][.][0-9]+", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 6362usize,
        id: "0fd8c4623a6e480c",
        pattern: "\\%u([0-9A-F]{4,4})",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/deprecated.php",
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
        index: 6928usize,
        id: "34edfb0c02d071df",
        pattern: "\\=([0-9a-f]{2})",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 351usize,
        id: "4e85b86bf58736b1",
        pattern: "%(?:([0-9A-F]{2}))",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN.pm",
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
        index: 7478usize,
        id: "793ea709e9ff3e97",
        pattern: "\\\\([0-7]{3})",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-cvsexportcommit.perl",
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
        index: 360usize,
        id: "8b211a4b7d1be527",
        pattern: "%([0-9a-fA-F]{2})",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI.pm",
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
        index: 13929usize,
        id: "a75534951c6678da",
        pattern: "youtu\\.be/([a-zA-Z0-9_-]{11})",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/youtube_tag.rb",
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
        index: 5036usize,
        id: "be0443452a2e4698",
        pattern: "OmniWeb/([0-9]{1,3})",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 4489usize,
        id: "eb528f3dc1c79911",
        pattern: "=([0-9A-F]{2})",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 358usize,
        id: "f7d0f82ec24406a7",
        pattern: "%([0-9A-Fa-f]{2})",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/Escape.pm",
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
        index: 8063usize,
        id: "1b4a913e206dea87",
        pattern: "\\n([\\x09\\x20]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpstan/phpstan-src/blob/65fd60974698cc523962a1100ae47c5152a8a20f/src/Fixable/PhpPrinterIndentationDetectorVisitor.php",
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
        index: 4769usize,
        id: "ab05d5f6e4718c29",
        pattern: "Chrome/([0-9.]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 5150usize,
        id: "c33ac8f2b58995eb",
        pattern: "Safari/([0-9]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Utils/UserAgentParser.php",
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
        index: 8072usize,
        id: "3fb51d970c6cce1a",
        pattern: "\\n>([>]*)From ",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/actions/mail/import.php",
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
        index: 4906usize,
        id: "10dda35fed968d77",
        pattern: "ISO8859([0-9]{0,2})",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_charset.php",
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
        index: 5049usize,
        id: "f57801a21e78ff0c",
        pattern: "PDA; (PalmOS)/sony/model ([a-z]+)/Revision",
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
        index: 453usize,
        id: "0268a8749c27b22f",
        pattern: "&amp;#[Xx](0*[1-9A-Fa-f][0-9A-Fa-f]{0,5});",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 13910usize,
        id: "a335b37f83b68ce7",
        pattern: "width=[\"']([0-9]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/media.php",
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
        index: 4934usize,
        id: "ef9e4d216619ea72",
        pattern: "Lenovo[_\\-]([A-Za-z0-9]+)",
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
        index: 228usize,
        id: "6c47b0d23c4afa2a",
        pattern: " fetchpriority=[\"']([A-Za-z]+)[\"']",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 248usize,
        id: "8487b28764ad17ac",
        pattern: " width=[\"']([0-9]+)[\"']",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 240usize,
        id: "b0fb084896e2719e",
        pattern: " loading=[\"']([A-Za-z]+)[\"']",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 231usize,
        id: "bf3bbfdb24752a73",
        pattern: " height=[\"']([0-9]+)[\"']",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 227usize,
        id: "f7e74f49fae2a84d",
        pattern: " decoding=[\"']([A-Za-z]+)[\"']",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/media.php",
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
        index: 423usize,
        id: "5305a27bd94bebbf",
        pattern: "&#[Xx]([0-9A-Fa-f]+);",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 3683usize,
        id: "07ef9efec32ae874",
        pattern: "03010[0,1][0-9a-fA-F]{308,310}2500",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/exploit_cve_2018_0802.yar",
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
        index: 3682usize,
        id: "da450d89367585af",
        pattern: "03010[0,1][0-9a-fA-F]{108}00",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/exploit_cve_2017_11882.yar",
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
        index: 5404usize,
        id: "4c9e7c9354f3b9dd",
        pattern: "[*][a-zA-Z][a-zA-Z0-9]*",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/barrettotte/vscode-ibmi-languages/blob/49a32800fb6dc5c6fb89349156e32320f6c978f3/syntaxes/mi.tmLanguage.json",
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
        index: 7506usize,
        id: "07d27e10f81d0685",
        pattern: "\\\\A[a-z][a-z0-9_]*\\\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/pops/pcore.rb",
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
        index: 5166usize,
        id: "40fc8abf6045ca0a",
        pattern: "Softbank/[12]\\.0/([A-Za-z0-9]+)",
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
        index: 4665usize,
        id: "e5e295499b4664c6",
        pattern: "Black[Bb]erry([0-9]+)",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 4664usize,
        id: "a6050bff5ae10043",
        pattern: "Black[Bb]erry ([0-9]+);",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 5522usize,
        id: "880627544d6df6d5",
        pattern: "[1][.][0-9][.][0-9]+",
        engine: "W3C XML Schema regex",
        url: "https://github.com/OpenSimulationInterface/osi-sensor-model-packaging/blob/9fe6d0b1d3328667d228361d807a88a61727534e/osmp.xsd",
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
    fn setup_rust_0fd8c4623a6e480c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0FD8C4623A6E480C,
        GROUP_NAME,
        "count_rust_u_0_9a_f_0fd8c4623a6e480c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0fd8c4623a6e480c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0fd8c4623a6e480c)]
    fn rust_0fd8c4623a6e480c(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0fd8c4623a6e480c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0fd8c4623a6e480c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0FD8C4623A6E480C,
        GROUP_NAME,
        "count_rust_u_0_9a_f_0fd8c4623a6e480c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0fd8c4623a6e480c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0fd8c4623a6e480c)]
    fn reference_0fd8c4623a6e480c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0fd8c4623a6e480c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34edfb0c02d071df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34EDFB0C02D071DF,
        GROUP_NAME,
        "count_rust_0_9a_f_2_34edfb0c02d071df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34edfb0c02d071df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34edfb0c02d071df)]
    fn rust_34edfb0c02d071df(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34edfb0c02d071df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34edfb0c02d071df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34EDFB0C02D071DF,
        GROUP_NAME,
        "count_rust_0_9a_f_2_34edfb0c02d071df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34edfb0c02d071df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34edfb0c02d071df)]
    fn reference_34edfb0c02d071df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34edfb0c02d071df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4e85b86bf58736b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4E85B86BF58736B1,
        GROUP_NAME,
        "count_rust_0_9a_f_2_4e85b86bf58736b1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4e85b86bf58736b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4e85b86bf58736b1)]
    fn rust_4e85b86bf58736b1(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4e85b86bf58736b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4e85b86bf58736b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4E85B86BF58736B1,
        GROUP_NAME,
        "count_rust_0_9a_f_2_4e85b86bf58736b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4e85b86bf58736b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4e85b86bf58736b1)]
    fn reference_4e85b86bf58736b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4e85b86bf58736b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_793ea709e9ff3e97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_793EA709E9FF3E97, GROUP_NAME, "count_rust_0_7_3_793ea709e9ff3e97")]
    #[bench::empty(args = (0usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::space_run(args = (8usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::alternating(args = (10usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_793ea709e9ff3e97)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_793ea709e9ff3e97)]
    fn rust_793ea709e9ff3e97(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_793ea709e9ff3e97"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_793ea709e9ff3e97(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_793EA709E9FF3E97,
        GROUP_NAME,
        "count_rust_0_7_3_793ea709e9ff3e97"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_793ea709e9ff3e97)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_793ea709e9ff3e97)]
    fn reference_793ea709e9ff3e97(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_793ea709e9ff3e97"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b211a4b7d1be527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B211A4B7D1BE527,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_8b211a4b7d1be527"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b211a4b7d1be527)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b211a4b7d1be527)]
    fn rust_8b211a4b7d1be527(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b211a4b7d1be527"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b211a4b7d1be527(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B211A4B7D1BE527,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_8b211a4b7d1be527"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b211a4b7d1be527)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b211a4b7d1be527)]
    fn reference_8b211a4b7d1be527(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b211a4b7d1be527"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a75534951c6678da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A75534951C6678DA,
        GROUP_NAME,
        "count_rust_youtu_be_a_za_a75534951c6678da"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a75534951c6678da)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a75534951c6678da)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a75534951c6678da)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a75534951c6678da)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a75534951c6678da)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a75534951c6678da)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a75534951c6678da)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a75534951c6678da)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a75534951c6678da)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a75534951c6678da)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a75534951c6678da)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a75534951c6678da)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a75534951c6678da)]
    fn rust_a75534951c6678da(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a75534951c6678da"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a75534951c6678da(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A75534951C6678DA,
        GROUP_NAME,
        "count_rust_youtu_be_a_za_a75534951c6678da"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a75534951c6678da)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a75534951c6678da)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a75534951c6678da)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a75534951c6678da)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a75534951c6678da)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a75534951c6678da)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a75534951c6678da)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a75534951c6678da)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a75534951c6678da)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a75534951c6678da)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a75534951c6678da)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a75534951c6678da)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a75534951c6678da)]
    fn reference_a75534951c6678da(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a75534951c6678da"
        );
        std::hint::black_box(result)
    }
    fn setup_native_be0443452a2e4698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BE0443452A2E4698,
        GROUP_NAME,
        "count_pcre_omniweb_0_9_1_be0443452a2e4698"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_be0443452a2e4698)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_be0443452a2e4698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_be0443452a2e4698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_be0443452a2e4698)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_be0443452a2e4698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_be0443452a2e4698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_be0443452a2e4698)]
    #[bench::zero_run(args = (7usize), setup = setup_native_be0443452a2e4698)]
    #[bench::space_run(args = (8usize), setup = setup_native_be0443452a2e4698)]
    #[bench::newline_run(args = (9usize), setup = setup_native_be0443452a2e4698)]
    #[bench::alternating(args = (10usize), setup = setup_native_be0443452a2e4698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_be0443452a2e4698)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_be0443452a2e4698)]
    fn native_be0443452a2e4698(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_be0443452a2e4698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_be0443452a2e4698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BE0443452A2E4698,
        GROUP_NAME,
        "count_rust_omniweb_0_9_1_be0443452a2e4698"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::space_run(args = (8usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::alternating(args = (10usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_be0443452a2e4698)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_be0443452a2e4698)]
    fn rust_be0443452a2e4698(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_be0443452a2e4698"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_be0443452a2e4698(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BE0443452A2E4698,
        GROUP_NAME,
        "count_rust_omniweb_0_9_1_be0443452a2e4698"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_be0443452a2e4698)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_be0443452a2e4698)]
    fn reference_be0443452a2e4698(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_be0443452a2e4698"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb528f3dc1c79911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB528F3DC1C79911,
        GROUP_NAME,
        "count_rust_0_9a_f_2_eb528f3dc1c79911"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb528f3dc1c79911)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb528f3dc1c79911)]
    fn rust_eb528f3dc1c79911(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb528f3dc1c79911"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb528f3dc1c79911(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB528F3DC1C79911,
        GROUP_NAME,
        "count_rust_0_9a_f_2_eb528f3dc1c79911"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb528f3dc1c79911)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb528f3dc1c79911)]
    fn reference_eb528f3dc1c79911(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb528f3dc1c79911"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7d0f82ec24406a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7D0F82EC24406A7,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f7d0f82ec24406a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7d0f82ec24406a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7d0f82ec24406a7)]
    fn rust_f7d0f82ec24406a7(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7d0f82ec24406a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7d0f82ec24406a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7D0F82EC24406A7,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_f7d0f82ec24406a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7d0f82ec24406a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7d0f82ec24406a7)]
    fn reference_f7d0f82ec24406a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7d0f82ec24406a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1b4a913e206dea87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_1B4A913E206DEA87,
        GROUP_NAME,
        "count_pcre_n_x09_x20_1b4a913e206dea87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::space_run(args = (8usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::alternating(args = (10usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1b4a913e206dea87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1b4a913e206dea87)]
    fn native_1b4a913e206dea87(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1b4a913e206dea87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b4a913e206dea87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B4A913E206DEA87,
        GROUP_NAME,
        "count_rust_n_x09_x20_1b4a913e206dea87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b4a913e206dea87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b4a913e206dea87)]
    fn rust_1b4a913e206dea87(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b4a913e206dea87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b4a913e206dea87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B4A913E206DEA87,
        GROUP_NAME,
        "count_rust_n_x09_x20_1b4a913e206dea87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b4a913e206dea87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b4a913e206dea87)]
    fn reference_1b4a913e206dea87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b4a913e206dea87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab05d5f6e4718c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB05D5F6E4718C29,
        GROUP_NAME,
        "count_rust_chrome_0_9_ab05d5f6e4718c29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab05d5f6e4718c29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab05d5f6e4718c29)]
    fn rust_ab05d5f6e4718c29(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab05d5f6e4718c29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab05d5f6e4718c29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB05D5F6E4718C29,
        GROUP_NAME,
        "count_rust_chrome_0_9_ab05d5f6e4718c29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab05d5f6e4718c29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab05d5f6e4718c29)]
    fn reference_ab05d5f6e4718c29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab05d5f6e4718c29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c33ac8f2b58995eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C33AC8F2B58995EB,
        GROUP_NAME,
        "count_rust_safari_0_9_c33ac8f2b58995eb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c33ac8f2b58995eb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c33ac8f2b58995eb)]
    fn rust_c33ac8f2b58995eb(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c33ac8f2b58995eb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c33ac8f2b58995eb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C33AC8F2B58995EB,
        GROUP_NAME,
        "count_rust_safari_0_9_c33ac8f2b58995eb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c33ac8f2b58995eb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c33ac8f2b58995eb)]
    fn reference_c33ac8f2b58995eb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c33ac8f2b58995eb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3fb51d970c6cce1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3FB51D970C6CCE1A,
        GROUP_NAME,
        "count_rust_n_from_3fb51d970c6cce1a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3fb51d970c6cce1a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3fb51d970c6cce1a)]
    fn rust_3fb51d970c6cce1a(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3fb51d970c6cce1a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3fb51d970c6cce1a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3FB51D970C6CCE1A,
        GROUP_NAME,
        "count_rust_n_from_3fb51d970c6cce1a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3fb51d970c6cce1a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3fb51d970c6cce1a)]
    fn reference_3fb51d970c6cce1a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3fb51d970c6cce1a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_10dda35fed968d77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_10DDA35FED968D77,
        GROUP_NAME,
        "count_pcre_iso8859_0_9_0_10dda35fed968d77"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_10dda35fed968d77)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_10dda35fed968d77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_10dda35fed968d77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_10dda35fed968d77)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_10dda35fed968d77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_10dda35fed968d77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_10dda35fed968d77)]
    #[bench::zero_run(args = (7usize), setup = setup_native_10dda35fed968d77)]
    #[bench::space_run(args = (8usize), setup = setup_native_10dda35fed968d77)]
    #[bench::newline_run(args = (9usize), setup = setup_native_10dda35fed968d77)]
    #[bench::alternating(args = (10usize), setup = setup_native_10dda35fed968d77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_10dda35fed968d77)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_10dda35fed968d77)]
    fn native_10dda35fed968d77(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_10dda35fed968d77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_10dda35fed968d77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_10DDA35FED968D77,
        GROUP_NAME,
        "count_rust_iso8859_0_9_0_10dda35fed968d77"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::space_run(args = (8usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::alternating(args = (10usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_10dda35fed968d77)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_10dda35fed968d77)]
    fn rust_10dda35fed968d77(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_10dda35fed968d77"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_10dda35fed968d77(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_10DDA35FED968D77,
        GROUP_NAME,
        "count_rust_iso8859_0_9_0_10dda35fed968d77"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_10dda35fed968d77)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_10dda35fed968d77)]
    fn reference_10dda35fed968d77(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_10dda35fed968d77"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f57801a21e78ff0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F57801A21E78FF0C,
        GROUP_NAME,
        "count_rust_pda_palmos_sony_model_f57801a21e78ff0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f57801a21e78ff0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f57801a21e78ff0c)]
    fn rust_f57801a21e78ff0c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f57801a21e78ff0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f57801a21e78ff0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F57801A21E78FF0C,
        GROUP_NAME,
        "count_rust_pda_palmos_sony_model_f57801a21e78ff0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f57801a21e78ff0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f57801a21e78ff0c)]
    fn reference_f57801a21e78ff0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f57801a21e78ff0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0268a8749c27b22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0268A8749C27B22F,
        GROUP_NAME,
        "count_rust_amp_xx_0_1_0268a8749c27b22f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0268a8749c27b22f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0268a8749c27b22f)]
    fn rust_0268a8749c27b22f(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0268a8749c27b22f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0268a8749c27b22f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0268A8749C27B22F,
        GROUP_NAME,
        "count_rust_amp_xx_0_1_0268a8749c27b22f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0268a8749c27b22f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0268a8749c27b22f)]
    fn reference_0268a8749c27b22f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0268a8749c27b22f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a335b37f83b68ce7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A335B37F83B68CE7,
        GROUP_NAME,
        "count_rust_width_0_9_a335b37f83b68ce7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a335b37f83b68ce7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a335b37f83b68ce7)]
    fn rust_a335b37f83b68ce7(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a335b37f83b68ce7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a335b37f83b68ce7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A335B37F83B68CE7,
        GROUP_NAME,
        "count_rust_width_0_9_a335b37f83b68ce7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a335b37f83b68ce7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a335b37f83b68ce7)]
    fn reference_a335b37f83b68ce7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a335b37f83b68ce7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ef9e4d216619ea72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EF9E4D216619EA72,
        GROUP_NAME,
        "count_rust_lenovo_a_za_z0_ef9e4d216619ea72"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ef9e4d216619ea72)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ef9e4d216619ea72)]
    fn rust_ef9e4d216619ea72(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ef9e4d216619ea72"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ef9e4d216619ea72(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EF9E4D216619EA72,
        GROUP_NAME,
        "count_rust_lenovo_a_za_z0_ef9e4d216619ea72"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ef9e4d216619ea72)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ef9e4d216619ea72)]
    fn reference_ef9e4d216619ea72(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ef9e4d216619ea72"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6c47b0d23c4afa2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6C47B0D23C4AFA2A,
        GROUP_NAME,
        "count_rust_fetchpriority_a_za_z_6c47b0d23c4afa2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6c47b0d23c4afa2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6c47b0d23c4afa2a)]
    fn rust_6c47b0d23c4afa2a(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6c47b0d23c4afa2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6c47b0d23c4afa2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6C47B0D23C4AFA2A,
        GROUP_NAME,
        "count_rust_fetchpriority_a_za_z_6c47b0d23c4afa2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6c47b0d23c4afa2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6c47b0d23c4afa2a)]
    fn reference_6c47b0d23c4afa2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6c47b0d23c4afa2a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8487b28764ad17ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8487B28764AD17AC,
        GROUP_NAME,
        "count_rust_width_0_9_8487b28764ad17ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8487b28764ad17ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8487b28764ad17ac)]
    fn rust_8487b28764ad17ac(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8487b28764ad17ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8487b28764ad17ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8487B28764AD17AC,
        GROUP_NAME,
        "count_rust_width_0_9_8487b28764ad17ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8487b28764ad17ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8487b28764ad17ac)]
    fn reference_8487b28764ad17ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8487b28764ad17ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b0fb084896e2719e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B0FB084896E2719E,
        GROUP_NAME,
        "count_rust_loading_a_za_z_b0fb084896e2719e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b0fb084896e2719e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b0fb084896e2719e)]
    fn rust_b0fb084896e2719e(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b0fb084896e2719e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b0fb084896e2719e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B0FB084896E2719E,
        GROUP_NAME,
        "count_rust_loading_a_za_z_b0fb084896e2719e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b0fb084896e2719e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b0fb084896e2719e)]
    fn reference_b0fb084896e2719e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b0fb084896e2719e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bf3bbfdb24752a73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BF3BBFDB24752A73,
        GROUP_NAME,
        "count_rust_height_0_9_bf3bbfdb24752a73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bf3bbfdb24752a73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bf3bbfdb24752a73)]
    fn rust_bf3bbfdb24752a73(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bf3bbfdb24752a73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bf3bbfdb24752a73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BF3BBFDB24752A73,
        GROUP_NAME,
        "count_rust_height_0_9_bf3bbfdb24752a73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bf3bbfdb24752a73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bf3bbfdb24752a73)]
    fn reference_bf3bbfdb24752a73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bf3bbfdb24752a73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f7e74f49fae2a84d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F7E74F49FAE2A84D,
        GROUP_NAME,
        "count_rust_decoding_a_za_z_f7e74f49fae2a84d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f7e74f49fae2a84d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f7e74f49fae2a84d)]
    fn rust_f7e74f49fae2a84d(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f7e74f49fae2a84d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f7e74f49fae2a84d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F7E74F49FAE2A84D,
        GROUP_NAME,
        "count_rust_decoding_a_za_z_f7e74f49fae2a84d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f7e74f49fae2a84d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f7e74f49fae2a84d)]
    fn reference_f7e74f49fae2a84d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f7e74f49fae2a84d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5305a27bd94bebbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5305A27BD94BEBBF,
        GROUP_NAME,
        "count_rust_xx_0_9a_fa_5305a27bd94bebbf"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5305a27bd94bebbf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5305a27bd94bebbf)]
    fn rust_5305a27bd94bebbf(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5305a27bd94bebbf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5305a27bd94bebbf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5305A27BD94BEBBF,
        GROUP_NAME,
        "count_rust_xx_0_9a_fa_5305a27bd94bebbf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5305a27bd94bebbf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5305a27bd94bebbf)]
    fn reference_5305a27bd94bebbf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5305a27bd94bebbf"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07ef9efec32ae874(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07EF9EFEC32AE874,
        GROUP_NAME,
        "count_rust_03010_0_1_0_07ef9efec32ae874"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07ef9efec32ae874)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07ef9efec32ae874)]
    fn rust_07ef9efec32ae874(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07ef9efec32ae874"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07ef9efec32ae874(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07EF9EFEC32AE874,
        GROUP_NAME,
        "count_rust_03010_0_1_0_07ef9efec32ae874"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07ef9efec32ae874)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07ef9efec32ae874)]
    fn reference_07ef9efec32ae874(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07ef9efec32ae874"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_da450d89367585af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DA450D89367585AF,
        GROUP_NAME,
        "count_rust_03010_0_1_0_da450d89367585af"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_da450d89367585af)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_da450d89367585af)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_da450d89367585af)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_da450d89367585af)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_da450d89367585af)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_da450d89367585af)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_da450d89367585af)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_da450d89367585af)]
    #[bench::space_run(args = (8usize), setup = setup_rust_da450d89367585af)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_da450d89367585af)]
    #[bench::alternating(args = (10usize), setup = setup_rust_da450d89367585af)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_da450d89367585af)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_da450d89367585af)]
    fn rust_da450d89367585af(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_da450d89367585af"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_da450d89367585af(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DA450D89367585AF,
        GROUP_NAME,
        "count_rust_03010_0_1_0_da450d89367585af"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_da450d89367585af)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_da450d89367585af)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_da450d89367585af)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_da450d89367585af)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_da450d89367585af)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_da450d89367585af)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_da450d89367585af)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_da450d89367585af)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_da450d89367585af)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_da450d89367585af)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_da450d89367585af)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_da450d89367585af)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_da450d89367585af)]
    fn reference_da450d89367585af(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_da450d89367585af"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4c9e7c9354f3b9dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4C9E7C9354F3B9DD,
        GROUP_NAME,
        "count_rust_a_za_z_a_4c9e7c9354f3b9dd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4c9e7c9354f3b9dd)]
    fn rust_4c9e7c9354f3b9dd(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4c9e7c9354f3b9dd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4c9e7c9354f3b9dd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4C9E7C9354F3B9DD,
        GROUP_NAME,
        "count_rust_a_za_z_a_4c9e7c9354f3b9dd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4c9e7c9354f3b9dd)]
    fn reference_4c9e7c9354f3b9dd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4c9e7c9354f3b9dd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_07d27e10f81d0685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_07D27E10F81D0685,
        GROUP_NAME,
        "count_rust_a_a_z_a_07d27e10f81d0685"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::space_run(args = (8usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::alternating(args = (10usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_07d27e10f81d0685)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_07d27e10f81d0685)]
    fn rust_07d27e10f81d0685(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_07d27e10f81d0685"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_07d27e10f81d0685(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_07D27E10F81D0685,
        GROUP_NAME,
        "count_rust_a_a_z_a_07d27e10f81d0685"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_07d27e10f81d0685)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_07d27e10f81d0685)]
    fn reference_07d27e10f81d0685(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_07d27e10f81d0685"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_40fc8abf6045ca0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_40FC8ABF6045CA0A,
        GROUP_NAME,
        "count_rust_softbank_12_0_a_40fc8abf6045ca0a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_40fc8abf6045ca0a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_40fc8abf6045ca0a)]
    fn rust_40fc8abf6045ca0a(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_40fc8abf6045ca0a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_40fc8abf6045ca0a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_40FC8ABF6045CA0A,
        GROUP_NAME,
        "count_rust_softbank_12_0_a_40fc8abf6045ca0a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_40fc8abf6045ca0a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_40fc8abf6045ca0a)]
    fn reference_40fc8abf6045ca0a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_40fc8abf6045ca0a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e5e295499b4664c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E5E295499B4664C6,
        GROUP_NAME,
        "count_rust_black_bb_erry_0_e5e295499b4664c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e5e295499b4664c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e5e295499b4664c6)]
    fn rust_e5e295499b4664c6(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e5e295499b4664c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e5e295499b4664c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E5E295499B4664C6,
        GROUP_NAME,
        "count_rust_black_bb_erry_0_e5e295499b4664c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e5e295499b4664c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e5e295499b4664c6)]
    fn reference_e5e295499b4664c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e5e295499b4664c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a6050bff5ae10043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A6050BFF5AE10043,
        GROUP_NAME,
        "count_rust_black_bb_erry_0_a6050bff5ae10043"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a6050bff5ae10043)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a6050bff5ae10043)]
    fn rust_a6050bff5ae10043(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a6050bff5ae10043"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a6050bff5ae10043(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A6050BFF5AE10043,
        GROUP_NAME,
        "count_rust_black_bb_erry_0_a6050bff5ae10043"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a6050bff5ae10043)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a6050bff5ae10043)]
    fn reference_a6050bff5ae10043(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a6050bff5ae10043"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_880627544d6df6d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_880627544D6DF6D5,
        GROUP_NAME,
        "count_rust_1_0_9_0_880627544d6df6d5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_880627544d6df6d5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_880627544d6df6d5)]
    fn rust_880627544d6df6d5(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_880627544d6df6d5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_880627544d6df6d5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_880627544D6DF6D5,
        GROUP_NAME,
        "count_rust_1_0_9_0_880627544d6df6d5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_880627544d6df6d5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_880627544d6df6d5)]
    fn reference_880627544d6df6d5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_880627544d6df6d5"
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
                criterion::BenchmarkId::new(RUST_0FD8C4623A6E480C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0fd8c4623a6e480c(regime);
                    bencher.iter(|| rust_0fd8c4623a6e480c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0FD8C4623A6E480C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0fd8c4623a6e480c(regime);
                    bencher.iter(|| reference_0fd8c4623a6e480c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34EDFB0C02D071DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34edfb0c02d071df(regime);
                    bencher.iter(|| rust_34edfb0c02d071df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34EDFB0C02D071DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34edfb0c02d071df(regime);
                    bencher.iter(|| reference_34edfb0c02d071df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4E85B86BF58736B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4e85b86bf58736b1(regime);
                    bencher.iter(|| rust_4e85b86bf58736b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4E85B86BF58736B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4e85b86bf58736b1(regime);
                    bencher.iter(|| reference_4e85b86bf58736b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_793EA709E9FF3E97.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_793ea709e9ff3e97(regime);
                    bencher.iter(|| rust_793ea709e9ff3e97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_793EA709E9FF3E97.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_793ea709e9ff3e97(regime);
                    bencher.iter(|| reference_793ea709e9ff3e97(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B211A4B7D1BE527.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b211a4b7d1be527(regime);
                    bencher.iter(|| rust_8b211a4b7d1be527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B211A4B7D1BE527.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b211a4b7d1be527(regime);
                    bencher.iter(|| reference_8b211a4b7d1be527(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A75534951C6678DA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a75534951c6678da(regime);
                    bencher.iter(|| rust_a75534951c6678da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A75534951C6678DA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a75534951c6678da(regime);
                    bencher.iter(|| reference_a75534951c6678da(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BE0443452A2E4698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_be0443452a2e4698(regime);
                    bencher.iter(|| native_be0443452a2e4698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BE0443452A2E4698.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_be0443452a2e4698(regime);
                    bencher.iter(|| rust_be0443452a2e4698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BE0443452A2E4698.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_be0443452a2e4698(regime);
                    bencher.iter(|| reference_be0443452a2e4698(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB528F3DC1C79911.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb528f3dc1c79911(regime);
                    bencher.iter(|| rust_eb528f3dc1c79911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB528F3DC1C79911.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb528f3dc1c79911(regime);
                    bencher.iter(|| reference_eb528f3dc1c79911(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7D0F82EC24406A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7d0f82ec24406a7(regime);
                    bencher.iter(|| rust_f7d0f82ec24406a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7D0F82EC24406A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7d0f82ec24406a7(regime);
                    bencher.iter(|| reference_f7d0f82ec24406a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1B4A913E206DEA87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1b4a913e206dea87(regime);
                    bencher.iter(|| native_1b4a913e206dea87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B4A913E206DEA87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b4a913e206dea87(regime);
                    bencher.iter(|| rust_1b4a913e206dea87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B4A913E206DEA87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b4a913e206dea87(regime);
                    bencher.iter(|| reference_1b4a913e206dea87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB05D5F6E4718C29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab05d5f6e4718c29(regime);
                    bencher.iter(|| rust_ab05d5f6e4718c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB05D5F6E4718C29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab05d5f6e4718c29(regime);
                    bencher.iter(|| reference_ab05d5f6e4718c29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C33AC8F2B58995EB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c33ac8f2b58995eb(regime);
                    bencher.iter(|| rust_c33ac8f2b58995eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C33AC8F2B58995EB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c33ac8f2b58995eb(regime);
                    bencher.iter(|| reference_c33ac8f2b58995eb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3FB51D970C6CCE1A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3fb51d970c6cce1a(regime);
                    bencher.iter(|| rust_3fb51d970c6cce1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3FB51D970C6CCE1A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3fb51d970c6cce1a(regime);
                    bencher.iter(|| reference_3fb51d970c6cce1a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_10DDA35FED968D77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_10dda35fed968d77(regime);
                    bencher.iter(|| native_10dda35fed968d77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_10DDA35FED968D77.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_10dda35fed968d77(regime);
                    bencher.iter(|| rust_10dda35fed968d77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_10DDA35FED968D77.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_10dda35fed968d77(regime);
                    bencher.iter(|| reference_10dda35fed968d77(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F57801A21E78FF0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f57801a21e78ff0c(regime);
                    bencher.iter(|| rust_f57801a21e78ff0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F57801A21E78FF0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f57801a21e78ff0c(regime);
                    bencher.iter(|| reference_f57801a21e78ff0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0268A8749C27B22F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0268a8749c27b22f(regime);
                    bencher.iter(|| rust_0268a8749c27b22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0268A8749C27B22F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0268a8749c27b22f(regime);
                    bencher.iter(|| reference_0268a8749c27b22f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A335B37F83B68CE7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a335b37f83b68ce7(regime);
                    bencher.iter(|| rust_a335b37f83b68ce7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A335B37F83B68CE7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a335b37f83b68ce7(regime);
                    bencher.iter(|| reference_a335b37f83b68ce7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EF9E4D216619EA72.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ef9e4d216619ea72(regime);
                    bencher.iter(|| rust_ef9e4d216619ea72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EF9E4D216619EA72.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ef9e4d216619ea72(regime);
                    bencher.iter(|| reference_ef9e4d216619ea72(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6C47B0D23C4AFA2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6c47b0d23c4afa2a(regime);
                    bencher.iter(|| rust_6c47b0d23c4afa2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6C47B0D23C4AFA2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6c47b0d23c4afa2a(regime);
                    bencher.iter(|| reference_6c47b0d23c4afa2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8487B28764AD17AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8487b28764ad17ac(regime);
                    bencher.iter(|| rust_8487b28764ad17ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8487B28764AD17AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8487b28764ad17ac(regime);
                    bencher.iter(|| reference_8487b28764ad17ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B0FB084896E2719E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b0fb084896e2719e(regime);
                    bencher.iter(|| rust_b0fb084896e2719e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B0FB084896E2719E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b0fb084896e2719e(regime);
                    bencher.iter(|| reference_b0fb084896e2719e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BF3BBFDB24752A73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bf3bbfdb24752a73(regime);
                    bencher.iter(|| rust_bf3bbfdb24752a73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BF3BBFDB24752A73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bf3bbfdb24752a73(regime);
                    bencher.iter(|| reference_bf3bbfdb24752a73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F7E74F49FAE2A84D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f7e74f49fae2a84d(regime);
                    bencher.iter(|| rust_f7e74f49fae2a84d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F7E74F49FAE2A84D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f7e74f49fae2a84d(regime);
                    bencher.iter(|| reference_f7e74f49fae2a84d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5305A27BD94BEBBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5305a27bd94bebbf(regime);
                    bencher.iter(|| rust_5305a27bd94bebbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5305A27BD94BEBBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5305a27bd94bebbf(regime);
                    bencher.iter(|| reference_5305a27bd94bebbf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07EF9EFEC32AE874.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07ef9efec32ae874(regime);
                    bencher.iter(|| rust_07ef9efec32ae874(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07EF9EFEC32AE874.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07ef9efec32ae874(regime);
                    bencher.iter(|| reference_07ef9efec32ae874(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DA450D89367585AF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_da450d89367585af(regime);
                    bencher.iter(|| rust_da450d89367585af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DA450D89367585AF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_da450d89367585af(regime);
                    bencher.iter(|| reference_da450d89367585af(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4C9E7C9354F3B9DD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4c9e7c9354f3b9dd(regime);
                    bencher.iter(|| rust_4c9e7c9354f3b9dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4C9E7C9354F3B9DD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4c9e7c9354f3b9dd(regime);
                    bencher.iter(|| reference_4c9e7c9354f3b9dd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_07D27E10F81D0685.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_07d27e10f81d0685(regime);
                    bencher.iter(|| rust_07d27e10f81d0685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_07D27E10F81D0685.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_07d27e10f81d0685(regime);
                    bencher.iter(|| reference_07d27e10f81d0685(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_40FC8ABF6045CA0A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_40fc8abf6045ca0a(regime);
                    bencher.iter(|| rust_40fc8abf6045ca0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_40FC8ABF6045CA0A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_40fc8abf6045ca0a(regime);
                    bencher.iter(|| reference_40fc8abf6045ca0a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E5E295499B4664C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e5e295499b4664c6(regime);
                    bencher.iter(|| rust_e5e295499b4664c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E5E295499B4664C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e5e295499b4664c6(regime);
                    bencher.iter(|| reference_e5e295499b4664c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A6050BFF5AE10043.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a6050bff5ae10043(regime);
                    bencher.iter(|| rust_a6050bff5ae10043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A6050BFF5AE10043.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a6050bff5ae10043(regime);
                    bencher.iter(|| reference_a6050bff5ae10043(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_880627544D6DF6D5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_880627544d6df6d5(regime);
                    bencher.iter(|| rust_880627544d6df6d5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_880627544D6DF6D5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_880627544d6df6d5(regime);
                    bencher.iter(|| reference_880627544d6df6d5(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_0FD8C4623A6E480C , REFERENCE_0FD8C4623A6E480C , RUST_34EDFB0C02D071DF , REFERENCE_34EDFB0C02D071DF , RUST_4E85B86BF58736B1 , REFERENCE_4E85B86BF58736B1 , RUST_793EA709E9FF3E97 , REFERENCE_793EA709E9FF3E97 , RUST_8B211A4B7D1BE527 , REFERENCE_8B211A4B7D1BE527 , RUST_A75534951C6678DA , REFERENCE_A75534951C6678DA , NATIVE_BE0443452A2E4698 , RUST_BE0443452A2E4698 , REFERENCE_BE0443452A2E4698 , RUST_EB528F3DC1C79911 , REFERENCE_EB528F3DC1C79911 , RUST_F7D0F82EC24406A7 , REFERENCE_F7D0F82EC24406A7 , NATIVE_1B4A913E206DEA87 , RUST_1B4A913E206DEA87 , REFERENCE_1B4A913E206DEA87 , RUST_AB05D5F6E4718C29 , REFERENCE_AB05D5F6E4718C29 , RUST_C33AC8F2B58995EB , REFERENCE_C33AC8F2B58995EB , RUST_3FB51D970C6CCE1A , REFERENCE_3FB51D970C6CCE1A , NATIVE_10DDA35FED968D77 , RUST_10DDA35FED968D77 , REFERENCE_10DDA35FED968D77 , RUST_F57801A21E78FF0C , REFERENCE_F57801A21E78FF0C , RUST_0268A8749C27B22F , REFERENCE_0268A8749C27B22F , RUST_A335B37F83B68CE7 , REFERENCE_A335B37F83B68CE7 , RUST_EF9E4D216619EA72 , REFERENCE_EF9E4D216619EA72 , RUST_6C47B0D23C4AFA2A , REFERENCE_6C47B0D23C4AFA2A , RUST_8487B28764AD17AC , REFERENCE_8487B28764AD17AC , RUST_B0FB084896E2719E , REFERENCE_B0FB084896E2719E , RUST_BF3BBFDB24752A73 , REFERENCE_BF3BBFDB24752A73 , RUST_F7E74F49FAE2A84D , REFERENCE_F7E74F49FAE2A84D , RUST_5305A27BD94BEBBF , REFERENCE_5305A27BD94BEBBF , RUST_07EF9EFEC32AE874 , REFERENCE_07EF9EFEC32AE874 , RUST_DA450D89367585AF , REFERENCE_DA450D89367585AF , RUST_4C9E7C9354F3B9DD , REFERENCE_4C9E7C9354F3B9DD , RUST_07D27E10F81D0685 , REFERENCE_07D27E10F81D0685 , RUST_40FC8ABF6045CA0A , REFERENCE_40FC8ABF6045CA0A , RUST_E5E295499B4664C6 , REFERENCE_E5E295499B4664C6 , RUST_A6050BFF5AE10043 , REFERENCE_A6050BFF5AE10043 , RUST_880627544D6DF6D5 , REFERENCE_880627544D6DF6D5] , } , } ,);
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
