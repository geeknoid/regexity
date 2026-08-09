//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_012";
regexity::regex!(Native0, "^\\s*\\*\\/\\s*$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^\\s*\\*\\/\\s*$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "^[^:]*:\\d*\\z", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "^[^:]*:\\d*\\z", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "^\\s*\\*\\s*@\\S+", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "^\\s*\\*\\s*@\\S+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "^\\s*nplurals\\s*=\\s*(\\d+)\\s*;\\s+plural\\s*=\\s*(.+)$",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "^\\s*nplurals\\s*=\\s*(\\d+)\\s*;\\s+plural\\s*=\\s*(.+)$",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^\\s*RAND\\(\\s*\\)\\s*$", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^\\s*RAND\\(\\s*\\)\\s*$", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(
    Native5,
    "^[\\s]*`[^`]*`[\\.]`[^`]*` = [0-9]+",
    dialect = Pcre
);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^[\\s]*`[^`]*`[\\.]`[^`]*` = [0-9]+", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^.* \\(.*@[^ ]*\\).*", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^.* \\(.*@[^ ]*\\).*", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "^\\s*#include\\??\\s*\"(.+)\"", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "^\\s*#include\\??\\s*\"(.+)\"", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(
    Native8,
    "^\\s*git-svn-id:\\s(\\d+)\\@([a-f\\d\\-]+)",
    dialect = Pcre
);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(
    Rust8,
    "^\\s*git-svn-id:\\s(\\d+)\\@([a-f\\d\\-]+)",
    dialect = Rust
);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^0*(\\d+)\\.0*(\\d+)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^0*(\\d+)\\.0*(\\d+)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "^ *\\*?\\s*@([\\w\\-\\\\:]+) *(.*)$",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "^ *\\*?\\s*@([\\w\\-\\\\:]+) *(.*)$",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^ *\\*?\\s*@\\w", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^ *\\*?\\s*@\\w", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^[ ]*namespace .+ do\\n\\s*\\z", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^[ ]*namespace .+ do\\n\\s*\\z", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^ *config_name .*", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^ *config_name .*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(
    Native14,
    "^.{0,50}?([A-Za-z0-9]{1,30})_W;FOMA",
    dialect = Pcre
);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(
    Rust14,
    "^.{0,50}?([A-Za-z0-9]{1,30})_W;FOMA",
    dialect = Rust
);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(
    Native15,
    "^.{0,50}?([A-Za-z0-9]{1,30});FOMA",
    dialect = Pcre
);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^.{0,50}?([A-Za-z0-9]{1,30});FOMA", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^(?:.\\:)?[^:]+:(\\d+)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^(?:.\\:)?[^:]+:(\\d+)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^[+-]?\\d*\\.?(\\d*)$", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^[+-]?\\d*\\.?(\\d*)$", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "^\\W?(\\w+)\\W?\\.", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^\\W?(\\w+)\\W?\\.", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^[^<>{}]{0,64}$", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^[^<>{}]{0,64}$", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "^\\s{0,6}[0-9]{1,6}\\s{0,6}$", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "^\\s{0,6}[0-9]{1,6}\\s{0,6}$", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(
    Native21,
    "\\A[\"]?((https?://)[\\S]+)[\"]?\\z",
    dialect = Pcre
);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(
    Rust21,
    "\\A[\"]?((https?://)[\\S]+)[\"]?\\z",
    dialect = Rust
);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "^(?:5\\.5\\.5-)?(\\d+\\.\\d+\\.\\d+.*-MariaDB[^:]*)",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "^(?:5\\.5\\.5-)?(\\d+\\.\\d+\\.\\d+.*-MariaDB[^:]*)",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^>?(.+?)\\n+([^>]*)", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^>?(.+?)\\n+([^>]*)", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\A:?(.+?)(?::t([1-6]))?:?\\z", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\A:?(.+?)(?::t([1-6]))?:?\\z", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^\\^?([[:xdigit:]]+)\\s", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^\\^?([[:xdigit:]]+)\\s", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(
    Native26,
    "^'?(\\S+) +(\\S+) +(\\S+) (\\S+) (\\S*)$",
    dialect = Pcre
);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(
    Rust26,
    "^'?(\\S+) +(\\S+) +(\\S+) (\\S+) (\\S*)$",
    dialect = Rust
);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "^'?(\\S+) +(\\S+) +(\\S+) (\\S+) (\\S*) \\[.*\\]$",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "^'?(\\S+) +(\\S+) +(\\S+) (\\S+) (\\S*) \\[.*\\]$",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^\\^?[[:xdigit:]]+(\\s)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^\\^?[[:xdigit:]]+(\\s)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^/?[-\\w]+/[-\\w/]+$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^/?[-\\w]+/[-\\w/]+$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, "^\\-?\\d?\\.\\d+$", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, "^\\-?\\d?\\.\\d+$", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "^-?-?with-(.*)", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "^-?-?with-(.*)", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 12189usize,
        id: "6a99a0aa09efe7a2",
        pattern: "^\\s*\\*\\/\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/API/Proxy.php",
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
        index: 11363usize,
        id: "eb334c5ff8e263c7",
        pattern: "^[^:]*:\\d*\\z",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI/_server.pm",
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
        index: 12190usize,
        id: "26a0aca0dca4f217",
        pattern: "^\\s*\\*\\s*@\\S+",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/core/API/Proxy.php",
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
        index: 12241usize,
        id: "31371edc58f13a87",
        pattern: "^\\s*nplurals\\s*=\\s*(\\d+)\\s*;\\s+plural\\s*=\\s*(.+)$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/pomo/translations.php",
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
        index: 12162usize,
        id: "b2a3887a9e477b26",
        pattern: "^\\s*RAND\\(\\s*\\)\\s*$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 11274usize,
        id: "8f27a41051b1211e",
        pattern: "^[\\s]*`[^`]*`[\\.]`[^`]*` = [0-9]+",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/InsertEdit.php",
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
        index: 10373usize,
        id: "7c15b85c8949ad14",
        pattern: "^.* \\(.*@[^ ]*\\).*",
        engine: "POSIX BRE (GNU sed)",
        url: "https://github.com/nvm-sh/nvm/blob/6798d1dbc99e879f36a7d2eb2231104dc7e78e77/nvm.sh",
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
        index: 12029usize,
        id: "6876a015d600d328",
        pattern: "^\\s*#include\\??\\s*\"(.+)\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/fastlane/fastlane/blob/75b41e14dca1064b9dd1f626f6ab99f1dfa918a7/fastlane/lib/fastlane/helper/xcodeproj_helper.rb",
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
        index: 12236usize,
        id: "65de573289545b5a",
        pattern: "^\\s*git-svn-id:\\s(\\d+)\\@([a-f\\d\\-]+)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-svn.perl",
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
        index: 10490usize,
        id: "9576681a76e6baef",
        pattern: "^0*(\\d+)\\.0*(\\d+)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Pg.pm",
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
        index: 8589usize,
        id: "d9523c5d7da29cb6",
        pattern: "^ *\\*?\\s*@([\\w\\-\\\\:]+) *(.*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Scanner/DocblockParser.php",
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
        index: 8590usize,
        id: "2329aeb7274d34b4",
        pattern: "^ *\\*?\\s*@\\w",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Scanner/DocblockParser.php",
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
        index: 10928usize,
        id: "78a7d32be0153039",
        pattern: "^[ ]*namespace .+ do\\n\\s*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/railties/lib/rails/generators/actions.rb",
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
        index: 8592usize,
        id: "162b03de6ae7588f",
        pattern: "^ *config_name .*",
        engine: "Ruby Onigmo",
        url: "https://github.com/elastic/logstash/blob/dd88bfb8cc09443833c68c9bb59a8e420b00489c/tools/logstash-docgen/lib/logstash/docgen/static_parser.rb",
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
        index: 10420usize,
        id: "450d7b0db437099a",
        pattern: "^.{0,50}?([A-Za-z0-9]{1,30})_W;FOMA",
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
        index: 10419usize,
        id: "6bba17350a5376ac",
        pattern: "^.{0,50}?([A-Za-z0-9]{1,30});FOMA",
        engine: "UAParser regex (PCRE-compatible)",
        url: "https://github.com/ua-parser/uap-core/blob/73e7340c3ed8055051607b296bf46ead7aa5f19e/regexes.yaml",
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
        index: 9062usize,
        id: "98f4375b529b91b5",
        pattern: "^(?:.\\:)?[^:]+:(\\d+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/formatters/error_inspectors/compile_error_inspector.rb",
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
        index: 10976usize,
        id: "b6e02f6a66b5e104",
        pattern: "^[+-]?\\d*\\.?(\\d*)$",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Validation/Concerns/ValidatesAttributes.php",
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
        index: 11872usize,
        id: "97dbdee23d257fc2",
        pattern: "^\\W?(\\w+)\\W?\\.",
        engine: "Ruby Onigmo",
        url: "https://github.com/rails/rails/blob/e1f496d774049d0125b6128525d1bd3bff10e8f8/activerecord/lib/active_record/relation/query_methods.rb",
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
        index: 11369usize,
        id: "040798f397c1f571",
        pattern: "^[^<>{}]{0,64}$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Validate.php",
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
        index: 12288usize,
        id: "858a1440251fe8e0",
        pattern: "^\\s{0,6}[0-9]{1,6}\\s{0,6}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/kses.php",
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
        index: 7095usize,
        id: "9da9d7477bc20c6a",
        pattern: "\\A[\"]?((https?://)[\\S]+)[\"]?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/lib/search.rb",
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
        index: 9071usize,
        id: "99d00550e9d8c5d1",
        pattern: "^(?:5\\.5\\.5-)?(\\d+\\.\\d+\\.\\d+.*-MariaDB[^:]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/cakephp/cakephp/blob/df4da586b88909ae6929a3eba69d7aba5b6e21dc/src/Database/Driver/Mysql.php",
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
        index: 10620usize,
        id: "7c911490d5595285",
        pattern: "^>?(.+?)\\n+([^>]*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/SeqIO/fasta.pm",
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
        index: 7071usize,
        id: "ae6c9ac14041b04d",
        pattern: "\\A:?(.+?)(?::t([1-6]))?:?\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/discourse/discourse/blob/ed9f07d9f5cebcd9160c149cd179de98256e5dea/app/models/emoji.rb",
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
        index: 11948usize,
        id: "0ecf67ffc7043cce",
        pattern: "^\\^?([[:xdigit:]]+)\\s",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Log.pm",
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
        index: 8724usize,
        id: "18d3568572142a73",
        pattern: "^'?(\\S+) +(\\S+) +(\\S+) (\\S+) (\\S*)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/dpkg.rb",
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
        index: 8723usize,
        id: "560d4eeeadc6ce87",
        pattern: "^'?(\\S+) +(\\S+) +(\\S+) (\\S+) (\\S*) \\[.*\\]$",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/provider/package/dpkg.rb",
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
        index: 11954usize,
        id: "385cc0c4fbadaee0",
        pattern: "^\\^?[[:xdigit:]]+(\\s)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/perl/Git/SVN/Log.pm",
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
        index: 10446usize,
        id: "7953a4ea46e8e4b1",
        pattern: "^/?[-\\w]+/[-\\w/]+$",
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
        index: 11775usize,
        id: "88ffcb2a1d32b7bd",
        pattern: "^\\-?\\d?\\.\\d+$",
        engine: "PHP PCRE2",
        url: "https://github.com/vimeo/psalm/blob/7385c402699026d000ccce5f96415257c0ccc0d0/src/Psalm/Internal/Analyzer/Statements/Expression/BinaryOp/ArithmeticOpAnalyzer.php",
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
        index: 10341usize,
        id: "0a95cdcb98ae518b",
        pattern: "^-?-?with-(.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
    fn setup_native_6a99a0aa09efe7a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_6A99A0AA09EFE7A2, GROUP_NAME, "count_pcre_s_s_6a99a0aa09efe7a2")]
    #[bench::empty(args = (0usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::space_run(args = (8usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::alternating(args = (10usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6a99a0aa09efe7a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6a99a0aa09efe7a2)]
    fn native_6a99a0aa09efe7a2(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6a99a0aa09efe7a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6a99a0aa09efe7a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6A99A0AA09EFE7A2, GROUP_NAME, "count_rust_s_s_6a99a0aa09efe7a2")]
    #[bench::empty(args = (0usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6a99a0aa09efe7a2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6a99a0aa09efe7a2)]
    fn rust_6a99a0aa09efe7a2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6a99a0aa09efe7a2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6a99a0aa09efe7a2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6A99A0AA09EFE7A2,
        GROUP_NAME,
        "count_rust_s_s_6a99a0aa09efe7a2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6a99a0aa09efe7a2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6a99a0aa09efe7a2)]
    fn reference_6a99a0aa09efe7a2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6a99a0aa09efe7a2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb334c5ff8e263c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_EB334C5FF8E263C7, GROUP_NAME, "count_rust_d_z_eb334c5ff8e263c7")]
    #[bench::empty(args = (0usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb334c5ff8e263c7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb334c5ff8e263c7)]
    fn rust_eb334c5ff8e263c7(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb334c5ff8e263c7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb334c5ff8e263c7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB334C5FF8E263C7,
        GROUP_NAME,
        "count_rust_d_z_eb334c5ff8e263c7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb334c5ff8e263c7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb334c5ff8e263c7)]
    fn reference_eb334c5ff8e263c7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb334c5ff8e263c7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_26a0aca0dca4f217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_26A0ACA0DCA4F217, GROUP_NAME, "count_rust_s_s_s_26a0aca0dca4f217")]
    #[bench::empty(args = (0usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::space_run(args = (8usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::alternating(args = (10usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_26a0aca0dca4f217)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_26a0aca0dca4f217)]
    fn rust_26a0aca0dca4f217(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_26a0aca0dca4f217"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_26a0aca0dca4f217(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_26A0ACA0DCA4F217,
        GROUP_NAME,
        "count_rust_s_s_s_26a0aca0dca4f217"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_26a0aca0dca4f217)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_26a0aca0dca4f217)]
    fn reference_26a0aca0dca4f217(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_26a0aca0dca4f217"
        );
        std::hint::black_box(result)
    }
    fn setup_native_31371edc58f13a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_31371EDC58F13A87,
        GROUP_NAME,
        "count_pcre_s_nplurals_s_s_31371edc58f13a87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_31371edc58f13a87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_31371edc58f13a87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_31371edc58f13a87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_31371edc58f13a87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_31371edc58f13a87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_31371edc58f13a87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_31371edc58f13a87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_31371edc58f13a87)]
    #[bench::space_run(args = (8usize), setup = setup_native_31371edc58f13a87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_31371edc58f13a87)]
    #[bench::alternating(args = (10usize), setup = setup_native_31371edc58f13a87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_31371edc58f13a87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_31371edc58f13a87)]
    fn native_31371edc58f13a87(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_31371edc58f13a87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_31371edc58f13a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_31371EDC58F13A87,
        GROUP_NAME,
        "count_rust_s_nplurals_s_s_31371edc58f13a87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_31371edc58f13a87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_31371edc58f13a87)]
    fn rust_31371edc58f13a87(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_31371edc58f13a87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_31371edc58f13a87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_31371EDC58F13A87,
        GROUP_NAME,
        "count_rust_s_nplurals_s_s_31371edc58f13a87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_31371edc58f13a87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_31371edc58f13a87)]
    fn reference_31371edc58f13a87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_31371edc58f13a87"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b2a3887a9e477b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_B2A3887A9E477B26,
        GROUP_NAME,
        "count_pcre_s_rand_s_s_b2a3887a9e477b26"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::space_run(args = (8usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::alternating(args = (10usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b2a3887a9e477b26)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b2a3887a9e477b26)]
    fn native_b2a3887a9e477b26(input: support::Input) -> usize {
        let result = native_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b2a3887a9e477b26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b2a3887a9e477b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B2A3887A9E477B26,
        GROUP_NAME,
        "count_rust_s_rand_s_s_b2a3887a9e477b26"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b2a3887a9e477b26)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b2a3887a9e477b26)]
    fn rust_b2a3887a9e477b26(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b2a3887a9e477b26"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b2a3887a9e477b26(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B2A3887A9E477B26,
        GROUP_NAME,
        "count_rust_s_rand_s_s_b2a3887a9e477b26"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b2a3887a9e477b26)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b2a3887a9e477b26)]
    fn reference_b2a3887a9e477b26(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b2a3887a9e477b26"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8f27a41051b1211e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_8F27A41051B1211E, GROUP_NAME, "count_rust_s_0_9_8f27a41051b1211e")]
    #[bench::empty(args = (0usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8f27a41051b1211e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8f27a41051b1211e)]
    fn rust_8f27a41051b1211e(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8f27a41051b1211e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8f27a41051b1211e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8F27A41051B1211E,
        GROUP_NAME,
        "count_rust_s_0_9_8f27a41051b1211e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8f27a41051b1211e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8f27a41051b1211e)]
    fn reference_8f27a41051b1211e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8f27a41051b1211e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c15b85c8949ad14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C15B85C8949AD14,
        GROUP_NAME,
        "count_rust_pattern_7c15b85c8949ad14"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c15b85c8949ad14)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c15b85c8949ad14)]
    fn rust_7c15b85c8949ad14(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c15b85c8949ad14"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c15b85c8949ad14(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C15B85C8949AD14,
        GROUP_NAME,
        "count_rust_pattern_7c15b85c8949ad14"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c15b85c8949ad14)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c15b85c8949ad14)]
    fn reference_7c15b85c8949ad14(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c15b85c8949ad14"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6876a015d600d328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6876A015D600D328,
        GROUP_NAME,
        "count_pcre_s_include_s_6876a015d600d328"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6876a015d600d328)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6876a015d600d328)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6876a015d600d328)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6876a015d600d328)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6876a015d600d328)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6876a015d600d328)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6876a015d600d328)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6876a015d600d328)]
    #[bench::space_run(args = (8usize), setup = setup_native_6876a015d600d328)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6876a015d600d328)]
    #[bench::alternating(args = (10usize), setup = setup_native_6876a015d600d328)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6876a015d600d328)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6876a015d600d328)]
    fn native_6876a015d600d328(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6876a015d600d328"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6876a015d600d328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6876A015D600D328,
        GROUP_NAME,
        "count_rust_s_include_s_6876a015d600d328"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6876a015d600d328)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6876a015d600d328)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6876a015d600d328)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6876a015d600d328)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6876a015d600d328)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6876a015d600d328)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6876a015d600d328)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6876a015d600d328)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6876a015d600d328)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6876a015d600d328)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6876a015d600d328)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6876a015d600d328)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6876a015d600d328)]
    fn rust_6876a015d600d328(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6876a015d600d328"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6876a015d600d328(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6876A015D600D328,
        GROUP_NAME,
        "count_rust_s_include_s_6876a015d600d328"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6876a015d600d328)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6876a015d600d328)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6876a015d600d328)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6876a015d600d328)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6876a015d600d328)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6876a015d600d328)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6876a015d600d328)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6876a015d600d328)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6876a015d600d328)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6876a015d600d328)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6876a015d600d328)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6876a015d600d328)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6876a015d600d328)]
    fn reference_6876a015d600d328(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6876a015d600d328"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65de573289545b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65DE573289545B5A,
        GROUP_NAME,
        "count_pcre_s_git_svn_id_65de573289545b5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65de573289545b5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65de573289545b5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65de573289545b5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65de573289545b5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65de573289545b5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65de573289545b5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65de573289545b5a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65de573289545b5a)]
    #[bench::space_run(args = (8usize), setup = setup_native_65de573289545b5a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65de573289545b5a)]
    #[bench::alternating(args = (10usize), setup = setup_native_65de573289545b5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65de573289545b5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65de573289545b5a)]
    fn native_65de573289545b5a(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65de573289545b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65de573289545b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65DE573289545B5A,
        GROUP_NAME,
        "count_rust_s_git_svn_id_65de573289545b5a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65de573289545b5a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65de573289545b5a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65de573289545b5a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65de573289545b5a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65de573289545b5a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65de573289545b5a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65de573289545b5a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65de573289545b5a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65de573289545b5a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65de573289545b5a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65de573289545b5a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65de573289545b5a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65de573289545b5a)]
    fn rust_65de573289545b5a(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65de573289545b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65de573289545b5a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65DE573289545B5A,
        GROUP_NAME,
        "count_rust_s_git_svn_id_65de573289545b5a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65de573289545b5a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65de573289545b5a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65de573289545b5a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65de573289545b5a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65de573289545b5a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65de573289545b5a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65de573289545b5a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65de573289545b5a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65de573289545b5a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65de573289545b5a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65de573289545b5a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65de573289545b5a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65de573289545b5a)]
    fn reference_65de573289545b5a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65de573289545b5a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9576681a76e6baef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9576681A76E6BAEF,
        GROUP_NAME,
        "count_pcre_0_d_0_d_9576681a76e6baef"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9576681a76e6baef)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9576681a76e6baef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9576681a76e6baef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9576681a76e6baef)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9576681a76e6baef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9576681a76e6baef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9576681a76e6baef)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9576681a76e6baef)]
    #[bench::space_run(args = (8usize), setup = setup_native_9576681a76e6baef)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9576681a76e6baef)]
    #[bench::alternating(args = (10usize), setup = setup_native_9576681a76e6baef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9576681a76e6baef)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9576681a76e6baef)]
    fn native_9576681a76e6baef(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9576681a76e6baef"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9576681a76e6baef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9576681A76E6BAEF,
        GROUP_NAME,
        "count_rust_0_d_0_d_9576681a76e6baef"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9576681a76e6baef)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9576681a76e6baef)]
    fn rust_9576681a76e6baef(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9576681a76e6baef"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9576681a76e6baef(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9576681A76E6BAEF,
        GROUP_NAME,
        "count_rust_0_d_0_d_9576681a76e6baef"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9576681a76e6baef)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9576681a76e6baef)]
    fn reference_9576681a76e6baef(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9576681a76e6baef"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d9523c5d7da29cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_D9523C5D7DA29CB6, GROUP_NAME, "count_pcre_s_w_d9523c5d7da29cb6")]
    #[bench::empty(args = (0usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::space_run(args = (8usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::alternating(args = (10usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d9523c5d7da29cb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d9523c5d7da29cb6)]
    fn native_d9523c5d7da29cb6(input: support::Input) -> usize {
        let result = native_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d9523c5d7da29cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9523c5d7da29cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_D9523C5D7DA29CB6, GROUP_NAME, "count_rust_s_w_d9523c5d7da29cb6")]
    #[bench::empty(args = (0usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9523c5d7da29cb6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9523c5d7da29cb6)]
    fn rust_d9523c5d7da29cb6(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9523c5d7da29cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9523c5d7da29cb6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9523C5D7DA29CB6,
        GROUP_NAME,
        "count_rust_s_w_d9523c5d7da29cb6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9523c5d7da29cb6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9523c5d7da29cb6)]
    fn reference_d9523c5d7da29cb6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9523c5d7da29cb6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2329aeb7274d34b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2329AEB7274D34B4, GROUP_NAME, "count_rust_s_w_2329aeb7274d34b4")]
    #[bench::empty(args = (0usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2329aeb7274d34b4)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2329aeb7274d34b4)]
    fn rust_2329aeb7274d34b4(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2329aeb7274d34b4"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2329aeb7274d34b4(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2329AEB7274D34B4,
        GROUP_NAME,
        "count_rust_s_w_2329aeb7274d34b4"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2329aeb7274d34b4)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2329aeb7274d34b4)]
    fn reference_2329aeb7274d34b4(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2329aeb7274d34b4"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_78a7d32be0153039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_78A7D32BE0153039,
        GROUP_NAME,
        "count_rust_namespace_do_n_s_78a7d32be0153039"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::space_run(args = (8usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::alternating(args = (10usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_78a7d32be0153039)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_78a7d32be0153039)]
    fn rust_78a7d32be0153039(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_78a7d32be0153039"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_78a7d32be0153039(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_78A7D32BE0153039,
        GROUP_NAME,
        "count_rust_namespace_do_n_s_78a7d32be0153039"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_78a7d32be0153039)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_78a7d32be0153039)]
    fn reference_78a7d32be0153039(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_78a7d32be0153039"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_162b03de6ae7588f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_162B03DE6AE7588F,
        GROUP_NAME,
        "count_rust_config_name_162b03de6ae7588f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_162b03de6ae7588f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_162b03de6ae7588f)]
    fn rust_162b03de6ae7588f(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_162b03de6ae7588f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_162b03de6ae7588f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_162B03DE6AE7588F,
        GROUP_NAME,
        "count_rust_config_name_162b03de6ae7588f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_162b03de6ae7588f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_162b03de6ae7588f)]
    fn reference_162b03de6ae7588f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_162b03de6ae7588f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_450d7b0db437099a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_450D7B0DB437099A,
        GROUP_NAME,
        "count_pcre_0_50_a_za_450d7b0db437099a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_450d7b0db437099a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_450d7b0db437099a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_450d7b0db437099a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_450d7b0db437099a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_450d7b0db437099a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_450d7b0db437099a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_450d7b0db437099a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_450d7b0db437099a)]
    #[bench::space_run(args = (8usize), setup = setup_native_450d7b0db437099a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_450d7b0db437099a)]
    #[bench::alternating(args = (10usize), setup = setup_native_450d7b0db437099a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_450d7b0db437099a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_450d7b0db437099a)]
    fn native_450d7b0db437099a(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_450d7b0db437099a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_450d7b0db437099a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_450D7B0DB437099A,
        GROUP_NAME,
        "count_rust_0_50_a_za_450d7b0db437099a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_450d7b0db437099a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_450d7b0db437099a)]
    fn rust_450d7b0db437099a(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_450d7b0db437099a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_450d7b0db437099a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_450D7B0DB437099A,
        GROUP_NAME,
        "count_rust_0_50_a_za_450d7b0db437099a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_450d7b0db437099a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_450d7b0db437099a)]
    fn reference_450d7b0db437099a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_450d7b0db437099a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6bba17350a5376ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6BBA17350A5376AC,
        GROUP_NAME,
        "count_pcre_0_50_a_za_6bba17350a5376ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::space_run(args = (8usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::alternating(args = (10usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6bba17350a5376ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6bba17350a5376ac)]
    fn native_6bba17350a5376ac(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6bba17350a5376ac"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6bba17350a5376ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6BBA17350A5376AC,
        GROUP_NAME,
        "count_rust_0_50_a_za_6bba17350a5376ac"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6bba17350a5376ac)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6bba17350a5376ac)]
    fn rust_6bba17350a5376ac(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6bba17350a5376ac"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6bba17350a5376ac(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6BBA17350A5376AC,
        GROUP_NAME,
        "count_rust_0_50_a_za_6bba17350a5376ac"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6bba17350a5376ac)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6bba17350a5376ac)]
    fn reference_6bba17350a5376ac(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6bba17350a5376ac"
        );
        std::hint::black_box(result)
    }
    fn setup_native_98f4375b529b91b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_98F4375B529B91B5, GROUP_NAME, "count_pcre_d_98f4375b529b91b5")]
    #[bench::empty(args = (0usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::space_run(args = (8usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::alternating(args = (10usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_98f4375b529b91b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_98f4375b529b91b5)]
    fn native_98f4375b529b91b5(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_98f4375b529b91b5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98f4375b529b91b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_98F4375B529B91B5, GROUP_NAME, "count_rust_d_98f4375b529b91b5")]
    #[bench::empty(args = (0usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98f4375b529b91b5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98f4375b529b91b5)]
    fn rust_98f4375b529b91b5(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98f4375b529b91b5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98f4375b529b91b5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98F4375B529B91B5,
        GROUP_NAME,
        "count_rust_d_98f4375b529b91b5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98f4375b529b91b5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98f4375b529b91b5)]
    fn reference_98f4375b529b91b5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98f4375b529b91b5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_b6e02f6a66b5e104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_B6E02F6A66B5E104, GROUP_NAME, "count_pcre_d_d_b6e02f6a66b5e104")]
    #[bench::empty(args = (0usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::zero_run(args = (7usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::space_run(args = (8usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::newline_run(args = (9usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::alternating(args = (10usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_b6e02f6a66b5e104)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_b6e02f6a66b5e104)]
    fn native_b6e02f6a66b5e104(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_b6e02f6a66b5e104"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b6e02f6a66b5e104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_B6E02F6A66B5E104, GROUP_NAME, "count_rust_d_d_b6e02f6a66b5e104")]
    #[bench::empty(args = (0usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b6e02f6a66b5e104)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b6e02f6a66b5e104)]
    fn rust_b6e02f6a66b5e104(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b6e02f6a66b5e104"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b6e02f6a66b5e104(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B6E02F6A66B5E104,
        GROUP_NAME,
        "count_rust_d_d_b6e02f6a66b5e104"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b6e02f6a66b5e104)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b6e02f6a66b5e104)]
    fn reference_b6e02f6a66b5e104(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b6e02f6a66b5e104"
        );
        std::hint::black_box(result)
    }
    fn setup_native_97dbdee23d257fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_97DBDEE23D257FC2,
        GROUP_NAME,
        "count_pcre_w_w_w_97dbdee23d257fc2"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::zero_run(args = (7usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::space_run(args = (8usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::newline_run(args = (9usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::alternating(args = (10usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_97dbdee23d257fc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_97dbdee23d257fc2)]
    fn native_97dbdee23d257fc2(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_97dbdee23d257fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_97dbdee23d257fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_97DBDEE23D257FC2, GROUP_NAME, "count_rust_w_w_w_97dbdee23d257fc2")]
    #[bench::empty(args = (0usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_97dbdee23d257fc2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_97dbdee23d257fc2)]
    fn rust_97dbdee23d257fc2(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_97dbdee23d257fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_97dbdee23d257fc2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_97DBDEE23D257FC2,
        GROUP_NAME,
        "count_rust_w_w_w_97dbdee23d257fc2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_97dbdee23d257fc2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_97dbdee23d257fc2)]
    fn reference_97dbdee23d257fc2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_97dbdee23d257fc2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_040798f397c1f571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_040798F397C1F571,
        GROUP_NAME,
        "count_pcre_0_64_040798f397c1f571"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_040798f397c1f571)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_040798f397c1f571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_040798f397c1f571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_040798f397c1f571)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_040798f397c1f571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_040798f397c1f571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_040798f397c1f571)]
    #[bench::zero_run(args = (7usize), setup = setup_native_040798f397c1f571)]
    #[bench::space_run(args = (8usize), setup = setup_native_040798f397c1f571)]
    #[bench::newline_run(args = (9usize), setup = setup_native_040798f397c1f571)]
    #[bench::alternating(args = (10usize), setup = setup_native_040798f397c1f571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_040798f397c1f571)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_040798f397c1f571)]
    fn native_040798f397c1f571(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_040798f397c1f571"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_040798f397c1f571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_040798F397C1F571, GROUP_NAME, "count_rust_0_64_040798f397c1f571")]
    #[bench::empty(args = (0usize), setup = setup_rust_040798f397c1f571)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_040798f397c1f571)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_040798f397c1f571)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_040798f397c1f571)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_040798f397c1f571)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_040798f397c1f571)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_040798f397c1f571)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_040798f397c1f571)]
    #[bench::space_run(args = (8usize), setup = setup_rust_040798f397c1f571)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_040798f397c1f571)]
    #[bench::alternating(args = (10usize), setup = setup_rust_040798f397c1f571)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_040798f397c1f571)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_040798f397c1f571)]
    fn rust_040798f397c1f571(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_040798f397c1f571"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_040798f397c1f571(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_040798F397C1F571,
        GROUP_NAME,
        "count_rust_0_64_040798f397c1f571"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_040798f397c1f571)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_040798f397c1f571)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_040798f397c1f571)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_040798f397c1f571)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_040798f397c1f571)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_040798f397c1f571)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_040798f397c1f571)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_040798f397c1f571)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_040798f397c1f571)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_040798f397c1f571)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_040798f397c1f571)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_040798f397c1f571)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_040798f397c1f571)]
    fn reference_040798f397c1f571(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_040798f397c1f571"
        );
        std::hint::black_box(result)
    }
    fn setup_native_858a1440251fe8e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_858A1440251FE8E0,
        GROUP_NAME,
        "count_pcre_s_0_6_0_858a1440251fe8e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::zero_run(args = (7usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::space_run(args = (8usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::newline_run(args = (9usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::alternating(args = (10usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_858a1440251fe8e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_858a1440251fe8e0)]
    fn native_858a1440251fe8e0(input: support::Input) -> usize {
        let result = native_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_858a1440251fe8e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_858a1440251fe8e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_858A1440251FE8E0,
        GROUP_NAME,
        "count_rust_s_0_6_0_858a1440251fe8e0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_858a1440251fe8e0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_858a1440251fe8e0)]
    fn rust_858a1440251fe8e0(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_858a1440251fe8e0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_858a1440251fe8e0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_858A1440251FE8E0,
        GROUP_NAME,
        "count_rust_s_0_6_0_858a1440251fe8e0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_858a1440251fe8e0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_858a1440251fe8e0)]
    fn reference_858a1440251fe8e0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_858a1440251fe8e0"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9da9d7477bc20c6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9DA9D7477BC20C6A,
        GROUP_NAME,
        "count_rust_a_https_s_z_9da9d7477bc20c6a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9da9d7477bc20c6a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9da9d7477bc20c6a)]
    fn rust_9da9d7477bc20c6a(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9da9d7477bc20c6a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9da9d7477bc20c6a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9DA9D7477BC20C6A,
        GROUP_NAME,
        "count_rust_a_https_s_z_9da9d7477bc20c6a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9da9d7477bc20c6a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9da9d7477bc20c6a)]
    fn reference_9da9d7477bc20c6a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9da9d7477bc20c6a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_99d00550e9d8c5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_99D00550E9D8C5D1,
        GROUP_NAME,
        "count_pcre_5_5_5_d_99d00550e9d8c5d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::space_run(args = (8usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::alternating(args = (10usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_99d00550e9d8c5d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_99d00550e9d8c5d1)]
    fn native_99d00550e9d8c5d1(input: support::Input) -> usize {
        let result = native_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_99d00550e9d8c5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_99d00550e9d8c5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_99D00550E9D8C5D1,
        GROUP_NAME,
        "count_rust_5_5_5_d_99d00550e9d8c5d1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_99d00550e9d8c5d1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_99d00550e9d8c5d1)]
    fn rust_99d00550e9d8c5d1(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_99d00550e9d8c5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_99d00550e9d8c5d1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_99D00550E9D8C5D1,
        GROUP_NAME,
        "count_rust_5_5_5_d_99d00550e9d8c5d1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_99d00550e9d8c5d1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_99d00550e9d8c5d1)]
    fn reference_99d00550e9d8c5d1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_99d00550e9d8c5d1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7c911490d5595285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7C911490D5595285, GROUP_NAME, "count_pcre_n_7c911490d5595285")]
    #[bench::empty(args = (0usize), setup = setup_native_7c911490d5595285)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7c911490d5595285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7c911490d5595285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7c911490d5595285)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7c911490d5595285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7c911490d5595285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7c911490d5595285)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7c911490d5595285)]
    #[bench::space_run(args = (8usize), setup = setup_native_7c911490d5595285)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7c911490d5595285)]
    #[bench::alternating(args = (10usize), setup = setup_native_7c911490d5595285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7c911490d5595285)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7c911490d5595285)]
    fn native_7c911490d5595285(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7c911490d5595285"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c911490d5595285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7C911490D5595285, GROUP_NAME, "count_rust_n_7c911490d5595285")]
    #[bench::empty(args = (0usize), setup = setup_rust_7c911490d5595285)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c911490d5595285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c911490d5595285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c911490d5595285)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c911490d5595285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c911490d5595285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c911490d5595285)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c911490d5595285)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c911490d5595285)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c911490d5595285)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c911490d5595285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c911490d5595285)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c911490d5595285)]
    fn rust_7c911490d5595285(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c911490d5595285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c911490d5595285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C911490D5595285,
        GROUP_NAME,
        "count_rust_n_7c911490d5595285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c911490d5595285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c911490d5595285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c911490d5595285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c911490d5595285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c911490d5595285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c911490d5595285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c911490d5595285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c911490d5595285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c911490d5595285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c911490d5595285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c911490d5595285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c911490d5595285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c911490d5595285)]
    fn reference_7c911490d5595285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c911490d5595285"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ae6c9ac14041b04d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_AE6C9AC14041B04D,
        GROUP_NAME,
        "count_pcre_a_t_1_6_ae6c9ac14041b04d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::space_run(args = (8usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::alternating(args = (10usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ae6c9ac14041b04d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ae6c9ac14041b04d)]
    fn native_ae6c9ac14041b04d(input: support::Input) -> usize {
        let result = native_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ae6c9ac14041b04d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ae6c9ac14041b04d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AE6C9AC14041B04D,
        GROUP_NAME,
        "count_rust_a_t_1_6_ae6c9ac14041b04d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ae6c9ac14041b04d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ae6c9ac14041b04d)]
    fn rust_ae6c9ac14041b04d(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ae6c9ac14041b04d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ae6c9ac14041b04d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AE6C9AC14041B04D,
        GROUP_NAME,
        "count_rust_a_t_1_6_ae6c9ac14041b04d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ae6c9ac14041b04d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ae6c9ac14041b04d)]
    fn reference_ae6c9ac14041b04d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ae6c9ac14041b04d"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0ecf67ffc7043cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0ECF67FFC7043CCE,
        GROUP_NAME,
        "count_pcre_xdigit_s_0ecf67ffc7043cce"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::space_run(args = (8usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::alternating(args = (10usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0ecf67ffc7043cce)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0ecf67ffc7043cce)]
    fn native_0ecf67ffc7043cce(input: support::Input) -> usize {
        let result = native_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0ecf67ffc7043cce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0ecf67ffc7043cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0ECF67FFC7043CCE,
        GROUP_NAME,
        "count_rust_xdigit_s_0ecf67ffc7043cce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0ecf67ffc7043cce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0ecf67ffc7043cce)]
    fn rust_0ecf67ffc7043cce(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0ecf67ffc7043cce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0ecf67ffc7043cce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0ECF67FFC7043CCE,
        GROUP_NAME,
        "count_rust_xdigit_s_0ecf67ffc7043cce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0ecf67ffc7043cce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0ecf67ffc7043cce)]
    fn reference_0ecf67ffc7043cce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0ecf67ffc7043cce"
        );
        std::hint::black_box(result)
    }
    fn setup_native_18d3568572142a73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_18D3568572142A73,
        GROUP_NAME,
        "count_pcre_s_s_s_s_18d3568572142a73"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_18d3568572142a73)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_18d3568572142a73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_18d3568572142a73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_18d3568572142a73)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_18d3568572142a73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_18d3568572142a73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_18d3568572142a73)]
    #[bench::zero_run(args = (7usize), setup = setup_native_18d3568572142a73)]
    #[bench::space_run(args = (8usize), setup = setup_native_18d3568572142a73)]
    #[bench::newline_run(args = (9usize), setup = setup_native_18d3568572142a73)]
    #[bench::alternating(args = (10usize), setup = setup_native_18d3568572142a73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_18d3568572142a73)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_18d3568572142a73)]
    fn native_18d3568572142a73(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_18d3568572142a73"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_18d3568572142a73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_18D3568572142A73,
        GROUP_NAME,
        "count_rust_s_s_s_s_18d3568572142a73"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_18d3568572142a73)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_18d3568572142a73)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_18d3568572142a73)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_18d3568572142a73)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_18d3568572142a73)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_18d3568572142a73)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_18d3568572142a73)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_18d3568572142a73)]
    #[bench::space_run(args = (8usize), setup = setup_rust_18d3568572142a73)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_18d3568572142a73)]
    #[bench::alternating(args = (10usize), setup = setup_rust_18d3568572142a73)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_18d3568572142a73)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_18d3568572142a73)]
    fn rust_18d3568572142a73(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_18d3568572142a73"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_18d3568572142a73(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_18D3568572142A73,
        GROUP_NAME,
        "count_rust_s_s_s_s_18d3568572142a73"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_18d3568572142a73)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_18d3568572142a73)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_18d3568572142a73)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_18d3568572142a73)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_18d3568572142a73)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_18d3568572142a73)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_18d3568572142a73)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_18d3568572142a73)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_18d3568572142a73)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_18d3568572142a73)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_18d3568572142a73)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_18d3568572142a73)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_18d3568572142a73)]
    fn reference_18d3568572142a73(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_18d3568572142a73"
        );
        std::hint::black_box(result)
    }
    fn setup_native_560d4eeeadc6ce87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_560D4EEEADC6CE87,
        GROUP_NAME,
        "count_pcre_s_s_s_s_560d4eeeadc6ce87"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::zero_run(args = (7usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::space_run(args = (8usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::newline_run(args = (9usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::alternating(args = (10usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_560d4eeeadc6ce87)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_560d4eeeadc6ce87)]
    fn native_560d4eeeadc6ce87(input: support::Input) -> usize {
        let result = native_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_560d4eeeadc6ce87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_560d4eeeadc6ce87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_560D4EEEADC6CE87,
        GROUP_NAME,
        "count_rust_s_s_s_s_560d4eeeadc6ce87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_560d4eeeadc6ce87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_560d4eeeadc6ce87)]
    fn rust_560d4eeeadc6ce87(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_560d4eeeadc6ce87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_560d4eeeadc6ce87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_560D4EEEADC6CE87,
        GROUP_NAME,
        "count_rust_s_s_s_s_560d4eeeadc6ce87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_560d4eeeadc6ce87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_560d4eeeadc6ce87)]
    fn reference_560d4eeeadc6ce87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_560d4eeeadc6ce87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_385cc0c4fbadaee0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_385CC0C4FBADAEE0,
        GROUP_NAME,
        "count_rust_xdigit_s_385cc0c4fbadaee0"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::space_run(args = (8usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::alternating(args = (10usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_385cc0c4fbadaee0)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_385cc0c4fbadaee0)]
    fn rust_385cc0c4fbadaee0(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_385cc0c4fbadaee0"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_385cc0c4fbadaee0(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_385CC0C4FBADAEE0,
        GROUP_NAME,
        "count_rust_xdigit_s_385cc0c4fbadaee0"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_385cc0c4fbadaee0)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_385cc0c4fbadaee0)]
    fn reference_385cc0c4fbadaee0(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_385cc0c4fbadaee0"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7953a4ea46e8e4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_7953A4EA46E8E4B1, GROUP_NAME, "count_pcre_w_w_7953a4ea46e8e4b1")]
    #[bench::empty(args = (0usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::space_run(args = (8usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::alternating(args = (10usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7953a4ea46e8e4b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7953a4ea46e8e4b1)]
    fn native_7953a4ea46e8e4b1(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7953a4ea46e8e4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7953a4ea46e8e4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7953A4EA46E8E4B1, GROUP_NAME, "count_rust_w_w_7953a4ea46e8e4b1")]
    #[bench::empty(args = (0usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7953a4ea46e8e4b1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7953a4ea46e8e4b1)]
    fn rust_7953a4ea46e8e4b1(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7953a4ea46e8e4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7953a4ea46e8e4b1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7953A4EA46E8E4B1,
        GROUP_NAME,
        "count_rust_w_w_7953a4ea46e8e4b1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7953a4ea46e8e4b1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7953a4ea46e8e4b1)]
    fn reference_7953a4ea46e8e4b1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7953a4ea46e8e4b1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88ffcb2a1d32b7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_88FFCB2A1D32B7BD, GROUP_NAME, "count_pcre_d_d_88ffcb2a1d32b7bd")]
    #[bench::empty(args = (0usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::space_run(args = (8usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::alternating(args = (10usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88ffcb2a1d32b7bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88ffcb2a1d32b7bd)]
    fn native_88ffcb2a1d32b7bd(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88ffcb2a1d32b7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88ffcb2a1d32b7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_88FFCB2A1D32B7BD, GROUP_NAME, "count_rust_d_d_88ffcb2a1d32b7bd")]
    #[bench::empty(args = (0usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88ffcb2a1d32b7bd)]
    fn rust_88ffcb2a1d32b7bd(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88ffcb2a1d32b7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88ffcb2a1d32b7bd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88FFCB2A1D32B7BD,
        GROUP_NAME,
        "count_rust_d_d_88ffcb2a1d32b7bd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88ffcb2a1d32b7bd)]
    fn reference_88ffcb2a1d32b7bd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88ffcb2a1d32b7bd"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0a95cdcb98ae518b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0A95CDCB98AE518B,
        GROUP_NAME,
        "count_pcre_with_0a95cdcb98ae518b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::space_run(args = (8usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::alternating(args = (10usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0a95cdcb98ae518b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0a95cdcb98ae518b)]
    fn native_0a95cdcb98ae518b(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0a95cdcb98ae518b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0a95cdcb98ae518b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_0A95CDCB98AE518B, GROUP_NAME, "count_rust_with_0a95cdcb98ae518b")]
    #[bench::empty(args = (0usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0a95cdcb98ae518b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0a95cdcb98ae518b)]
    fn rust_0a95cdcb98ae518b(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0a95cdcb98ae518b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0a95cdcb98ae518b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0A95CDCB98AE518B,
        GROUP_NAME,
        "count_rust_with_0a95cdcb98ae518b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0a95cdcb98ae518b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0a95cdcb98ae518b)]
    fn reference_0a95cdcb98ae518b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0a95cdcb98ae518b"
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
                criterion::BenchmarkId::new(NATIVE_6A99A0AA09EFE7A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6a99a0aa09efe7a2(regime);
                    bencher.iter(|| native_6a99a0aa09efe7a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6A99A0AA09EFE7A2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6a99a0aa09efe7a2(regime);
                    bencher.iter(|| rust_6a99a0aa09efe7a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6A99A0AA09EFE7A2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6a99a0aa09efe7a2(regime);
                    bencher.iter(|| reference_6a99a0aa09efe7a2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB334C5FF8E263C7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb334c5ff8e263c7(regime);
                    bencher.iter(|| rust_eb334c5ff8e263c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB334C5FF8E263C7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb334c5ff8e263c7(regime);
                    bencher.iter(|| reference_eb334c5ff8e263c7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_26A0ACA0DCA4F217.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_26a0aca0dca4f217(regime);
                    bencher.iter(|| rust_26a0aca0dca4f217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_26A0ACA0DCA4F217.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_26a0aca0dca4f217(regime);
                    bencher.iter(|| reference_26a0aca0dca4f217(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_31371EDC58F13A87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_31371edc58f13a87(regime);
                    bencher.iter(|| native_31371edc58f13a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_31371EDC58F13A87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_31371edc58f13a87(regime);
                    bencher.iter(|| rust_31371edc58f13a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_31371EDC58F13A87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_31371edc58f13a87(regime);
                    bencher.iter(|| reference_31371edc58f13a87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B2A3887A9E477B26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b2a3887a9e477b26(regime);
                    bencher.iter(|| native_b2a3887a9e477b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B2A3887A9E477B26.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b2a3887a9e477b26(regime);
                    bencher.iter(|| rust_b2a3887a9e477b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B2A3887A9E477B26.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b2a3887a9e477b26(regime);
                    bencher.iter(|| reference_b2a3887a9e477b26(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8F27A41051B1211E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8f27a41051b1211e(regime);
                    bencher.iter(|| rust_8f27a41051b1211e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8F27A41051B1211E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8f27a41051b1211e(regime);
                    bencher.iter(|| reference_8f27a41051b1211e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C15B85C8949AD14.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c15b85c8949ad14(regime);
                    bencher.iter(|| rust_7c15b85c8949ad14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C15B85C8949AD14.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c15b85c8949ad14(regime);
                    bencher.iter(|| reference_7c15b85c8949ad14(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6876A015D600D328.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6876a015d600d328(regime);
                    bencher.iter(|| native_6876a015d600d328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6876A015D600D328.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6876a015d600d328(regime);
                    bencher.iter(|| rust_6876a015d600d328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6876A015D600D328.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6876a015d600d328(regime);
                    bencher.iter(|| reference_6876a015d600d328(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65DE573289545B5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65de573289545b5a(regime);
                    bencher.iter(|| native_65de573289545b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65DE573289545B5A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65de573289545b5a(regime);
                    bencher.iter(|| rust_65de573289545b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65DE573289545B5A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65de573289545b5a(regime);
                    bencher.iter(|| reference_65de573289545b5a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9576681A76E6BAEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9576681a76e6baef(regime);
                    bencher.iter(|| native_9576681a76e6baef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9576681A76E6BAEF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9576681a76e6baef(regime);
                    bencher.iter(|| rust_9576681a76e6baef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9576681A76E6BAEF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9576681a76e6baef(regime);
                    bencher.iter(|| reference_9576681a76e6baef(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D9523C5D7DA29CB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d9523c5d7da29cb6(regime);
                    bencher.iter(|| native_d9523c5d7da29cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9523C5D7DA29CB6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9523c5d7da29cb6(regime);
                    bencher.iter(|| rust_d9523c5d7da29cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9523C5D7DA29CB6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9523c5d7da29cb6(regime);
                    bencher.iter(|| reference_d9523c5d7da29cb6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2329AEB7274D34B4.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2329aeb7274d34b4(regime);
                    bencher.iter(|| rust_2329aeb7274d34b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2329AEB7274D34B4.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2329aeb7274d34b4(regime);
                    bencher.iter(|| reference_2329aeb7274d34b4(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_78A7D32BE0153039.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_78a7d32be0153039(regime);
                    bencher.iter(|| rust_78a7d32be0153039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_78A7D32BE0153039.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_78a7d32be0153039(regime);
                    bencher.iter(|| reference_78a7d32be0153039(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_162B03DE6AE7588F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_162b03de6ae7588f(regime);
                    bencher.iter(|| rust_162b03de6ae7588f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_162B03DE6AE7588F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_162b03de6ae7588f(regime);
                    bencher.iter(|| reference_162b03de6ae7588f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_450D7B0DB437099A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_450d7b0db437099a(regime);
                    bencher.iter(|| native_450d7b0db437099a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_450D7B0DB437099A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_450d7b0db437099a(regime);
                    bencher.iter(|| rust_450d7b0db437099a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_450D7B0DB437099A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_450d7b0db437099a(regime);
                    bencher.iter(|| reference_450d7b0db437099a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6BBA17350A5376AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6bba17350a5376ac(regime);
                    bencher.iter(|| native_6bba17350a5376ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6BBA17350A5376AC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6bba17350a5376ac(regime);
                    bencher.iter(|| rust_6bba17350a5376ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6BBA17350A5376AC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6bba17350a5376ac(regime);
                    bencher.iter(|| reference_6bba17350a5376ac(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_98F4375B529B91B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_98f4375b529b91b5(regime);
                    bencher.iter(|| native_98f4375b529b91b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98F4375B529B91B5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98f4375b529b91b5(regime);
                    bencher.iter(|| rust_98f4375b529b91b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98F4375B529B91B5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98f4375b529b91b5(regime);
                    bencher.iter(|| reference_98f4375b529b91b5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_B6E02F6A66B5E104.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_b6e02f6a66b5e104(regime);
                    bencher.iter(|| native_b6e02f6a66b5e104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B6E02F6A66B5E104.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b6e02f6a66b5e104(regime);
                    bencher.iter(|| rust_b6e02f6a66b5e104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B6E02F6A66B5E104.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b6e02f6a66b5e104(regime);
                    bencher.iter(|| reference_b6e02f6a66b5e104(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_97DBDEE23D257FC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_97dbdee23d257fc2(regime);
                    bencher.iter(|| native_97dbdee23d257fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_97DBDEE23D257FC2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_97dbdee23d257fc2(regime);
                    bencher.iter(|| rust_97dbdee23d257fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_97DBDEE23D257FC2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_97dbdee23d257fc2(regime);
                    bencher.iter(|| reference_97dbdee23d257fc2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_040798F397C1F571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_040798f397c1f571(regime);
                    bencher.iter(|| native_040798f397c1f571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_040798F397C1F571.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_040798f397c1f571(regime);
                    bencher.iter(|| rust_040798f397c1f571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_040798F397C1F571.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_040798f397c1f571(regime);
                    bencher.iter(|| reference_040798f397c1f571(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_858A1440251FE8E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_858a1440251fe8e0(regime);
                    bencher.iter(|| native_858a1440251fe8e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_858A1440251FE8E0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_858a1440251fe8e0(regime);
                    bencher.iter(|| rust_858a1440251fe8e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_858A1440251FE8E0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_858a1440251fe8e0(regime);
                    bencher.iter(|| reference_858a1440251fe8e0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9DA9D7477BC20C6A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9da9d7477bc20c6a(regime);
                    bencher.iter(|| rust_9da9d7477bc20c6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9DA9D7477BC20C6A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9da9d7477bc20c6a(regime);
                    bencher.iter(|| reference_9da9d7477bc20c6a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_99D00550E9D8C5D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_99d00550e9d8c5d1(regime);
                    bencher.iter(|| native_99d00550e9d8c5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_99D00550E9D8C5D1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_99d00550e9d8c5d1(regime);
                    bencher.iter(|| rust_99d00550e9d8c5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_99D00550E9D8C5D1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_99d00550e9d8c5d1(regime);
                    bencher.iter(|| reference_99d00550e9d8c5d1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7C911490D5595285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7c911490d5595285(regime);
                    bencher.iter(|| native_7c911490d5595285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C911490D5595285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c911490d5595285(regime);
                    bencher.iter(|| rust_7c911490d5595285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C911490D5595285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c911490d5595285(regime);
                    bencher.iter(|| reference_7c911490d5595285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_AE6C9AC14041B04D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ae6c9ac14041b04d(regime);
                    bencher.iter(|| native_ae6c9ac14041b04d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AE6C9AC14041B04D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ae6c9ac14041b04d(regime);
                    bencher.iter(|| rust_ae6c9ac14041b04d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AE6C9AC14041B04D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ae6c9ac14041b04d(regime);
                    bencher.iter(|| reference_ae6c9ac14041b04d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0ECF67FFC7043CCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0ecf67ffc7043cce(regime);
                    bencher.iter(|| native_0ecf67ffc7043cce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0ECF67FFC7043CCE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0ecf67ffc7043cce(regime);
                    bencher.iter(|| rust_0ecf67ffc7043cce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0ECF67FFC7043CCE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0ecf67ffc7043cce(regime);
                    bencher.iter(|| reference_0ecf67ffc7043cce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_18D3568572142A73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_18d3568572142a73(regime);
                    bencher.iter(|| native_18d3568572142a73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_18D3568572142A73.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_18d3568572142a73(regime);
                    bencher.iter(|| rust_18d3568572142a73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_18D3568572142A73.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_18d3568572142a73(regime);
                    bencher.iter(|| reference_18d3568572142a73(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_560D4EEEADC6CE87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_560d4eeeadc6ce87(regime);
                    bencher.iter(|| native_560d4eeeadc6ce87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_560D4EEEADC6CE87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_560d4eeeadc6ce87(regime);
                    bencher.iter(|| rust_560d4eeeadc6ce87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_560D4EEEADC6CE87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_560d4eeeadc6ce87(regime);
                    bencher.iter(|| reference_560d4eeeadc6ce87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_385CC0C4FBADAEE0.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_385cc0c4fbadaee0(regime);
                    bencher.iter(|| rust_385cc0c4fbadaee0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_385CC0C4FBADAEE0.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_385cc0c4fbadaee0(regime);
                    bencher.iter(|| reference_385cc0c4fbadaee0(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7953A4EA46E8E4B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7953a4ea46e8e4b1(regime);
                    bencher.iter(|| native_7953a4ea46e8e4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7953A4EA46E8E4B1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7953a4ea46e8e4b1(regime);
                    bencher.iter(|| rust_7953a4ea46e8e4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7953A4EA46E8E4B1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7953a4ea46e8e4b1(regime);
                    bencher.iter(|| reference_7953a4ea46e8e4b1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88FFCB2A1D32B7BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88ffcb2a1d32b7bd(regime);
                    bencher.iter(|| native_88ffcb2a1d32b7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88FFCB2A1D32B7BD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88ffcb2a1d32b7bd(regime);
                    bencher.iter(|| rust_88ffcb2a1d32b7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88FFCB2A1D32B7BD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88ffcb2a1d32b7bd(regime);
                    bencher.iter(|| reference_88ffcb2a1d32b7bd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0A95CDCB98AE518B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0a95cdcb98ae518b(regime);
                    bencher.iter(|| native_0a95cdcb98ae518b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0A95CDCB98AE518B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0a95cdcb98ae518b(regime);
                    bencher.iter(|| rust_0a95cdcb98ae518b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0A95CDCB98AE518B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0a95cdcb98ae518b(regime);
                    bencher.iter(|| reference_0a95cdcb98ae518b(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_6A99A0AA09EFE7A2 , RUST_6A99A0AA09EFE7A2 , REFERENCE_6A99A0AA09EFE7A2 , RUST_EB334C5FF8E263C7 , REFERENCE_EB334C5FF8E263C7 , RUST_26A0ACA0DCA4F217 , REFERENCE_26A0ACA0DCA4F217 , NATIVE_31371EDC58F13A87 , RUST_31371EDC58F13A87 , REFERENCE_31371EDC58F13A87 , NATIVE_B2A3887A9E477B26 , RUST_B2A3887A9E477B26 , REFERENCE_B2A3887A9E477B26 , RUST_8F27A41051B1211E , REFERENCE_8F27A41051B1211E , RUST_7C15B85C8949AD14 , REFERENCE_7C15B85C8949AD14 , NATIVE_6876A015D600D328 , RUST_6876A015D600D328 , REFERENCE_6876A015D600D328 , NATIVE_65DE573289545B5A , RUST_65DE573289545B5A , REFERENCE_65DE573289545B5A , NATIVE_9576681A76E6BAEF , RUST_9576681A76E6BAEF , REFERENCE_9576681A76E6BAEF , NATIVE_D9523C5D7DA29CB6 , RUST_D9523C5D7DA29CB6 , REFERENCE_D9523C5D7DA29CB6 , RUST_2329AEB7274D34B4 , REFERENCE_2329AEB7274D34B4 , RUST_78A7D32BE0153039 , REFERENCE_78A7D32BE0153039 , RUST_162B03DE6AE7588F , REFERENCE_162B03DE6AE7588F , NATIVE_450D7B0DB437099A , RUST_450D7B0DB437099A , REFERENCE_450D7B0DB437099A , NATIVE_6BBA17350A5376AC , RUST_6BBA17350A5376AC , REFERENCE_6BBA17350A5376AC , NATIVE_98F4375B529B91B5 , RUST_98F4375B529B91B5 , REFERENCE_98F4375B529B91B5 , NATIVE_B6E02F6A66B5E104 , RUST_B6E02F6A66B5E104 , REFERENCE_B6E02F6A66B5E104 , NATIVE_97DBDEE23D257FC2 , RUST_97DBDEE23D257FC2 , REFERENCE_97DBDEE23D257FC2 , NATIVE_040798F397C1F571 , RUST_040798F397C1F571 , REFERENCE_040798F397C1F571 , NATIVE_858A1440251FE8E0 , RUST_858A1440251FE8E0 , REFERENCE_858A1440251FE8E0 , RUST_9DA9D7477BC20C6A , REFERENCE_9DA9D7477BC20C6A , NATIVE_99D00550E9D8C5D1 , RUST_99D00550E9D8C5D1 , REFERENCE_99D00550E9D8C5D1 , NATIVE_7C911490D5595285 , RUST_7C911490D5595285 , REFERENCE_7C911490D5595285 , NATIVE_AE6C9AC14041B04D , RUST_AE6C9AC14041B04D , REFERENCE_AE6C9AC14041B04D , NATIVE_0ECF67FFC7043CCE , RUST_0ECF67FFC7043CCE , REFERENCE_0ECF67FFC7043CCE , NATIVE_18D3568572142A73 , RUST_18D3568572142A73 , REFERENCE_18D3568572142A73 , NATIVE_560D4EEEADC6CE87 , RUST_560D4EEEADC6CE87 , REFERENCE_560D4EEEADC6CE87 , RUST_385CC0C4FBADAEE0 , REFERENCE_385CC0C4FBADAEE0 , NATIVE_7953A4EA46E8E4B1 , RUST_7953A4EA46E8E4B1 , REFERENCE_7953A4EA46E8E4B1 , NATIVE_88FFCB2A1D32B7BD , RUST_88FFCB2A1D32B7BD , REFERENCE_88FFCB2A1D32B7BD , NATIVE_0A95CDCB98AE518B , RUST_0A95CDCB98AE518B , REFERENCE_0A95CDCB98AE518B] , } , } ,);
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
