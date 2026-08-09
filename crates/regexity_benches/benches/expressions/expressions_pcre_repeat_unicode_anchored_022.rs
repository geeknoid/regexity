//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_anchored_022";
regexity::regex!(Native0, "^Basic [a-z\\d/+]*={0,2}$", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "^Basic [a-z\\d/+]*={0,2}$", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\A---\\s*\\r?\\n", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\A---\\s*\\r?\\n", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "\\A#!.*\\r?\\n\\z", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "\\A#!.*\\r?\\n\\z", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "^HTTP/[^\\s]*\\s(.*?)\\s", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "^HTTP/[^\\s]*\\s(.*?)\\s", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "^Subject.*[^[:ascii:]]", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "^Subject.*[^[:ascii:]]", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "^<\\s*\\/([^\\s]+?)\\s*>$", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "^<\\s*\\/([^\\s]+?)\\s*>$", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "^define\\(\\s*'([A-Z_]+)',([ ]+)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "^define\\(\\s*'([A-Z_]+)',([ ]+)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "^dimension.*of ([0-9]+) rows.*of ([0-9]+) columns",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "^dimension.*of ([0-9]+) rows.*of ([0-9]+) columns",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "^---\\s*\\n(.*?)\\n---\\s*\\n", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "^---\\s*\\n(.*?)\\n---\\s*\\n", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "^All\\s*\\[(.*)\\]$", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "^All\\s*\\[(.*)\\]$", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "^git://[^/]*github\\.com/", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "^git://[^/]*github\\.com/", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "^<\\?xml.*\\?>", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "^<\\?xml.*\\?>", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "^# .*SquirrelCalc", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "^# .*SquirrelCalc", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "^processor\\s*:", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "^processor\\s*:", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "^\\+.*#\\[Group\\('redis'\\)\\]", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "^\\+.*#\\[Group\\('redis'\\)\\]", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "^http://[^/]*\\.apache\\.org", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "^http://[^/]*\\.apache\\.org", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "^homebrew/cask.*/", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "^homebrew/cask.*/", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "^http://[^/]*\\.github\\.io/", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "^http://[^/]*\\.github\\.io/", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "^http://[^/]*\\.sourceforge\\.io/",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "^http://[^/]*\\.sourceforge\\.io/", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "^git://[^/]*gitorious\\.org/", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "^git://[^/]*gitorious\\.org/", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\A 1 \\s* ; \\z", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\A 1 \\s* ; \\z", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "^http://github\\.com/.*\\.git$", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "^http://github\\.com/.*\\.git$", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "^ .* \\S+ \\t ", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "^ .* \\S+ \\t ", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "^ .* [^\\t]+ \\t", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "^ .* [^\\t]+ \\t", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "\\A<svg .*>[\\s]*\\z", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "\\A<svg .*>[\\s]*\\z", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "^#![^\\n]*perl[^\\n]*\\n", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "^#![^\\n]*perl[^\\n]*\\n", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "^\\(\\s*binary\\s*\\)$", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "^\\(\\s*binary\\s*\\)$", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(
    Native27,
    "\\A \\s* [#][#] \\s* use \\s+ critic",
    dialect = Pcre
);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(
    Rust27,
    "\\A \\s* [#][#] \\s* use \\s+ critic",
    dialect = Rust
);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "^<\\s*\\[\\[?[^\\[\\]]+\\]", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "^<\\s*\\[\\[?[^\\[\\]]+\\]", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "^python(@)?(\\d\\.\\d+)$", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "^python(@)?(\\d\\.\\d+)$", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "^I should (not )?see \"(.*)\" in \"(.*)\" if platform supports symlinks$",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "^I should (not )?see \"(.*)\" in \"(.*)\" if platform supports symlinks$",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "^I should (not )?see \"(.*)\" in \"(.*)\" if platform does not support symlinks$",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "^I should (not )?see \"(.*)\" in \"(.*)\" if platform does not support symlinks$",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 10677usize,
        id: "9732598db0ebdcdc",
        pattern: "^Basic [a-z\\d/+]*={0,2}$",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/load.php",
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
        index: 7058usize,
        id: "0509841b41bfa99d",
        pattern: "\\A---\\s*\\r?\\n",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/lib/jekyll/utils.rb",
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
        index: 6964usize,
        id: "ecc49ef741b8e621",
        pattern: "\\A#!.*\\r?\\n\\z",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/lib/PhpParser/ParserAbstract.php",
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
        index: 10736usize,
        id: "2e5ec78c0efeb16d",
        pattern: "^HTTP/[^\\s]*\\s(.*?)\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-snoopy.php",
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
        index: 10855usize,
        id: "eac414d7d6ba9e42",
        pattern: "^Subject.*[^[:ascii:]]",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-send-email.perl",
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
        index: 10594usize,
        id: "6f0db3208da67f3a",
        pattern: "^<\\s*\\/([^\\s]+?)\\s*>$",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Helpers/Truncator.php",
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
        index: 12466usize,
        id: "65b74188c5702b06",
        pattern: "^define\\(\\s*'([A-Z_]+)',([ ]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/setup-config.php",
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
        index: 12476usize,
        id: "8420f8913636ba39",
        pattern: "^dimension.*of ([0-9]+) rows.*of ([0-9]+) columns",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/Spreadsheet-Read-0.48/Read.pm",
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
        index: 10322usize,
        id: "9438bb70ce815a71",
        pattern: "^---\\s*\\n(.*?)\\n---\\s*\\n",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_specifications.pl",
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
        index: 10671usize,
        id: "f3c2c41a8ae90d5c",
        pattern: "^All\\s*\\[(.*)\\]$",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/src/Core/ExtraProperty/Form/ConstraintRowPresenter.php",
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
        index: 12535usize,
        id: "1b46014a46985575",
        pattern: "^git://[^/]*github\\.com/",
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
        index: 10588usize,
        id: "1dee2cfd1ecbf388",
        pattern: "^<\\?xml.*\\?>",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Twig/Extension/GravExtension.php",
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
        index: 8638usize,
        id: "44c701f9be567d8c",
        pattern: "^# .*SquirrelCalc",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/testdist/Spreadsheet-Read-0.48/Read.pm",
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
        index: 12801usize,
        id: "6dd088160d3a57ae",
        pattern: "^processor\\s*:",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Lib/Dashboard/CpuLoadMonitorWidget.php",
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
        index: 11764usize,
        id: "8e43426fa5c7c940",
        pattern: "^\\+.*#\\[Group\\('redis'\\)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/DevOps/StaticAnalyze/Danger/Rules/RedisGroupUsage.php",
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
        index: 12583usize,
        id: "a676802e8f7f64c8",
        pattern: "^http://[^/]*\\.apache\\.org",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 12565usize,
        id: "cc012ca8219b20e2",
        pattern: "^homebrew/cask.*/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/search.rb",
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
        index: 12584usize,
        id: "d10b12c7303097b8",
        pattern: "^http://[^/]*\\.github\\.io/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 12585usize,
        id: "d9108e8bd3841fe5",
        pattern: "^http://[^/]*\\.sourceforge\\.io/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/homepage_helper.rb",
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
        index: 12536usize,
        id: "e3e51398aa91729a",
        pattern: "^git://[^/]*gitorious\\.org/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 6951usize,
        id: "a9dc2a2e3ffa87e5",
        pattern: "\\A 1 \\s* ; \\z",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/Modules/RequireEndWithOne.pm",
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
        index: 12590usize,
        id: "d5fd2d2a6c1541ba",
        pattern: "^http://github\\.com/.*\\.git$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/shared/url_helper.rb",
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
        index: 8598usize,
        id: "2e6a76195e636999",
        pattern: "^ .* \\S+ \\t ",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/CodeLayout/ProhibitHardTabs.pm",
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
        index: 8597usize,
        id: "95d9e53b8a8853c8",
        pattern: "^ .* [^\\t]+ \\t",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Policy/CodeLayout/ProhibitHardTabs.pm",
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
        index: 7072usize,
        id: "e6bd3ed872b743ff",
        pattern: "\\A<svg .*>[\\s]*\\z",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/navigation_link.rb",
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
        index: 8653usize,
        id: "526a1eafb076ce2a",
        pattern: "^#![^\\n]*perl[^\\n]*\\n",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/build/preprocessor",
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
        index: 11735usize,
        id: "ca02932adbecede5",
        pattern: "^\\(\\s*binary\\s*\\)$",
        engine: "PHP PCRE2",
        url: "https://github.com/squizlabs/PHP_CodeSniffer/blob/c6c65ca0dc8608ba87631523b97b2f8d5351a854/src/Tokenizers/PHP.php",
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
        index: 6960usize,
        id: "51762477e06b98f9",
        pattern: "\\A \\s* [#][#] \\s* use \\s+ critic",
        engine: "Perl Regexp",
        url: "https://github.com/Perl-Critic/Perl-Critic/blob/368a20326ab47ec7c4b800a2c943feea87cd183e/lib/Perl/Critic/Annotation.pm",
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
        index: 10596usize,
        id: "466682303a7af155",
        pattern: "^<\\s*\\[\\[?[^\\[\\]]+\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/shortcodes.php",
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
        index: 12807usize,
        id: "868dced173930605",
        pattern: "^python(@)?(\\d\\.\\d+)$",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/rubocops/lines.rb",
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
        index: 10766usize,
        id: "15ae9bdeab6d5432",
        pattern: "^I should (not )?see \"(.*)\" in \"(.*)\" if platform supports symlinks$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
        index: 10765usize,
        id: "6ea7741de5d3fa29",
        pattern: "^I should (not )?see \"(.*)\" in \"(.*)\" if platform does not support symlinks$",
        engine: "Ruby Onigmo",
        url: "https://github.com/jekyll/jekyll/blob/74d751339d3e534aa51d5d7b0640e9bd743509e4/features/step_definitions.rb",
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
    fn setup_native_9732598db0ebdcdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9732598DB0EBDCDC,
        GROUP_NAME,
        "count_pcre_basic_a_z_d_9732598db0ebdcdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::space_run(args = (8usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::alternating(args = (10usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9732598db0ebdcdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9732598db0ebdcdc)]
    fn native_9732598db0ebdcdc(input: support::Input) -> usize {
        let result = native_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9732598db0ebdcdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9732598db0ebdcdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9732598DB0EBDCDC,
        GROUP_NAME,
        "count_rust_basic_a_z_d_9732598db0ebdcdc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9732598db0ebdcdc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9732598db0ebdcdc)]
    fn rust_9732598db0ebdcdc(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9732598db0ebdcdc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9732598db0ebdcdc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9732598DB0EBDCDC,
        GROUP_NAME,
        "count_rust_basic_a_z_d_9732598db0ebdcdc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9732598db0ebdcdc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9732598db0ebdcdc)]
    fn reference_9732598db0ebdcdc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9732598db0ebdcdc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0509841b41bfa99d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0509841B41BFA99D,
        GROUP_NAME,
        "count_rust_a_s_r_n_0509841b41bfa99d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0509841b41bfa99d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0509841b41bfa99d)]
    fn rust_0509841b41bfa99d(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0509841b41bfa99d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0509841b41bfa99d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0509841B41BFA99D,
        GROUP_NAME,
        "count_rust_a_s_r_n_0509841b41bfa99d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0509841b41bfa99d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0509841b41bfa99d)]
    fn reference_0509841b41bfa99d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0509841b41bfa99d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ecc49ef741b8e621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ECC49EF741B8E621,
        GROUP_NAME,
        "count_rust_a_r_n_z_ecc49ef741b8e621"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ecc49ef741b8e621)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ecc49ef741b8e621)]
    fn rust_ecc49ef741b8e621(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ecc49ef741b8e621"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ecc49ef741b8e621(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ECC49EF741B8E621,
        GROUP_NAME,
        "count_rust_a_r_n_z_ecc49ef741b8e621"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ecc49ef741b8e621)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ecc49ef741b8e621)]
    fn reference_ecc49ef741b8e621(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ecc49ef741b8e621"
        );
        std::hint::black_box(result)
    }
    fn setup_native_2e5ec78c0efeb16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_2E5EC78C0EFEB16D,
        GROUP_NAME,
        "count_pcre_http_s_s_s_2e5ec78c0efeb16d"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::zero_run(args = (7usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::space_run(args = (8usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::newline_run(args = (9usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::alternating(args = (10usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_2e5ec78c0efeb16d)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_2e5ec78c0efeb16d)]
    fn native_2e5ec78c0efeb16d(input: support::Input) -> usize {
        let result = native_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_2e5ec78c0efeb16d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e5ec78c0efeb16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2E5EC78C0EFEB16D,
        GROUP_NAME,
        "count_rust_http_s_s_s_2e5ec78c0efeb16d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e5ec78c0efeb16d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e5ec78c0efeb16d)]
    fn rust_2e5ec78c0efeb16d(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e5ec78c0efeb16d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e5ec78c0efeb16d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E5EC78C0EFEB16D,
        GROUP_NAME,
        "count_rust_http_s_s_s_2e5ec78c0efeb16d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e5ec78c0efeb16d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e5ec78c0efeb16d)]
    fn reference_2e5ec78c0efeb16d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e5ec78c0efeb16d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eac414d7d6ba9e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EAC414D7D6BA9E42,
        GROUP_NAME,
        "count_rust_subject_ascii_eac414d7d6ba9e42"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eac414d7d6ba9e42)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eac414d7d6ba9e42)]
    fn rust_eac414d7d6ba9e42(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eac414d7d6ba9e42"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eac414d7d6ba9e42(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EAC414D7D6BA9E42,
        GROUP_NAME,
        "count_rust_subject_ascii_eac414d7d6ba9e42"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eac414d7d6ba9e42)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eac414d7d6ba9e42)]
    fn reference_eac414d7d6ba9e42(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eac414d7d6ba9e42"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6f0db3208da67f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6F0DB3208DA67F3A,
        GROUP_NAME,
        "count_pcre_s_s_s_6f0db3208da67f3a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::space_run(args = (8usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::alternating(args = (10usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6f0db3208da67f3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6f0db3208da67f3a)]
    fn native_6f0db3208da67f3a(input: support::Input) -> usize {
        let result = native_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6f0db3208da67f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6f0db3208da67f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6F0DB3208DA67F3A, GROUP_NAME, "count_rust_s_s_s_6f0db3208da67f3a")]
    #[bench::empty(args = (0usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6f0db3208da67f3a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6f0db3208da67f3a)]
    fn rust_6f0db3208da67f3a(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6f0db3208da67f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6f0db3208da67f3a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6F0DB3208DA67F3A,
        GROUP_NAME,
        "count_rust_s_s_s_6f0db3208da67f3a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6f0db3208da67f3a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6f0db3208da67f3a)]
    fn reference_6f0db3208da67f3a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6f0db3208da67f3a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_65b74188c5702b06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_65B74188C5702B06,
        GROUP_NAME,
        "count_pcre_define_s_a_z_65b74188c5702b06"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_65b74188c5702b06)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_65b74188c5702b06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_65b74188c5702b06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_65b74188c5702b06)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_65b74188c5702b06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_65b74188c5702b06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_65b74188c5702b06)]
    #[bench::zero_run(args = (7usize), setup = setup_native_65b74188c5702b06)]
    #[bench::space_run(args = (8usize), setup = setup_native_65b74188c5702b06)]
    #[bench::newline_run(args = (9usize), setup = setup_native_65b74188c5702b06)]
    #[bench::alternating(args = (10usize), setup = setup_native_65b74188c5702b06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_65b74188c5702b06)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_65b74188c5702b06)]
    fn native_65b74188c5702b06(input: support::Input) -> usize {
        let result = native_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_65b74188c5702b06"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65b74188c5702b06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65B74188C5702B06,
        GROUP_NAME,
        "count_rust_define_s_a_z_65b74188c5702b06"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65b74188c5702b06)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65b74188c5702b06)]
    fn rust_65b74188c5702b06(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65b74188c5702b06"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65b74188c5702b06(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65B74188C5702B06,
        GROUP_NAME,
        "count_rust_define_s_a_z_65b74188c5702b06"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65b74188c5702b06)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65b74188c5702b06)]
    fn reference_65b74188c5702b06(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65b74188c5702b06"
        );
        std::hint::black_box(result)
    }
    fn setup_native_8420f8913636ba39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_8420F8913636BA39,
        GROUP_NAME,
        "count_pcre_dimension_of_0_9_8420f8913636ba39"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_8420f8913636ba39)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_8420f8913636ba39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_8420f8913636ba39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_8420f8913636ba39)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_8420f8913636ba39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_8420f8913636ba39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_8420f8913636ba39)]
    #[bench::zero_run(args = (7usize), setup = setup_native_8420f8913636ba39)]
    #[bench::space_run(args = (8usize), setup = setup_native_8420f8913636ba39)]
    #[bench::newline_run(args = (9usize), setup = setup_native_8420f8913636ba39)]
    #[bench::alternating(args = (10usize), setup = setup_native_8420f8913636ba39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_8420f8913636ba39)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_8420f8913636ba39)]
    fn native_8420f8913636ba39(input: support::Input) -> usize {
        let result = native_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_8420f8913636ba39"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8420f8913636ba39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8420F8913636BA39,
        GROUP_NAME,
        "count_rust_dimension_of_0_9_8420f8913636ba39"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8420f8913636ba39)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8420f8913636ba39)]
    fn rust_8420f8913636ba39(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8420f8913636ba39"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8420f8913636ba39(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8420F8913636BA39,
        GROUP_NAME,
        "count_rust_dimension_of_0_9_8420f8913636ba39"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8420f8913636ba39)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8420f8913636ba39)]
    fn reference_8420f8913636ba39(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8420f8913636ba39"
        );
        std::hint::black_box(result)
    }
    fn setup_native_9438bb70ce815a71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_9438BB70CE815A71,
        GROUP_NAME,
        "count_pcre_s_n_n_s_9438bb70ce815a71"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::zero_run(args = (7usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::space_run(args = (8usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::newline_run(args = (9usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::alternating(args = (10usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_9438bb70ce815a71)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_9438bb70ce815a71)]
    fn native_9438bb70ce815a71(input: support::Input) -> usize {
        let result = native_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_9438bb70ce815a71"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_9438bb70ce815a71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_9438BB70CE815A71,
        GROUP_NAME,
        "count_rust_s_n_n_s_9438bb70ce815a71"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::space_run(args = (8usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::alternating(args = (10usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_9438bb70ce815a71)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_9438bb70ce815a71)]
    fn rust_9438bb70ce815a71(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_9438bb70ce815a71"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_9438bb70ce815a71(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_9438BB70CE815A71,
        GROUP_NAME,
        "count_rust_s_n_n_s_9438bb70ce815a71"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_9438bb70ce815a71)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_9438bb70ce815a71)]
    fn reference_9438bb70ce815a71(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_9438bb70ce815a71"
        );
        std::hint::black_box(result)
    }
    fn setup_native_f3c2c41a8ae90d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_F3C2C41A8AE90D5C,
        GROUP_NAME,
        "count_pcre_all_s_f3c2c41a8ae90d5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::space_run(args = (8usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::alternating(args = (10usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_f3c2c41a8ae90d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_f3c2c41a8ae90d5c)]
    fn native_f3c2c41a8ae90d5c(input: support::Input) -> usize {
        let result = native_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_f3c2c41a8ae90d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f3c2c41a8ae90d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_F3C2C41A8AE90D5C, GROUP_NAME, "count_rust_all_s_f3c2c41a8ae90d5c")]
    #[bench::empty(args = (0usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f3c2c41a8ae90d5c)]
    fn rust_f3c2c41a8ae90d5c(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f3c2c41a8ae90d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f3c2c41a8ae90d5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F3C2C41A8AE90D5C,
        GROUP_NAME,
        "count_rust_all_s_f3c2c41a8ae90d5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f3c2c41a8ae90d5c)]
    fn reference_f3c2c41a8ae90d5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f3c2c41a8ae90d5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1b46014a46985575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1B46014A46985575,
        GROUP_NAME,
        "count_rust_git_github_com_1b46014a46985575"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1b46014a46985575)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1b46014a46985575)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1b46014a46985575)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1b46014a46985575)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1b46014a46985575)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1b46014a46985575)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1b46014a46985575)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1b46014a46985575)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1b46014a46985575)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1b46014a46985575)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1b46014a46985575)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1b46014a46985575)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1b46014a46985575)]
    fn rust_1b46014a46985575(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1b46014a46985575"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1b46014a46985575(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1B46014A46985575,
        GROUP_NAME,
        "count_rust_git_github_com_1b46014a46985575"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1b46014a46985575)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1b46014a46985575)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1b46014a46985575)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1b46014a46985575)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1b46014a46985575)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1b46014a46985575)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1b46014a46985575)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1b46014a46985575)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1b46014a46985575)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1b46014a46985575)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1b46014a46985575)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1b46014a46985575)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1b46014a46985575)]
    fn reference_1b46014a46985575(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1b46014a46985575"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1dee2cfd1ecbf388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1DEE2CFD1ECBF388, GROUP_NAME, "count_rust_xml_1dee2cfd1ecbf388")]
    #[bench::empty(args = (0usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1dee2cfd1ecbf388)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1dee2cfd1ecbf388)]
    fn rust_1dee2cfd1ecbf388(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1dee2cfd1ecbf388"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1dee2cfd1ecbf388(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1DEE2CFD1ECBF388,
        GROUP_NAME,
        "count_rust_xml_1dee2cfd1ecbf388"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1dee2cfd1ecbf388)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1dee2cfd1ecbf388)]
    fn reference_1dee2cfd1ecbf388(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1dee2cfd1ecbf388"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_44c701f9be567d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_44C701F9BE567D8C,
        GROUP_NAME,
        "count_rust_squirrelcalc_44c701f9be567d8c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_44c701f9be567d8c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_44c701f9be567d8c)]
    fn rust_44c701f9be567d8c(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_44c701f9be567d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_44c701f9be567d8c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_44C701F9BE567D8C,
        GROUP_NAME,
        "count_rust_squirrelcalc_44c701f9be567d8c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_44c701f9be567d8c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_44c701f9be567d8c)]
    fn reference_44c701f9be567d8c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_44c701f9be567d8c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6dd088160d3a57ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DD088160D3A57AE,
        GROUP_NAME,
        "count_rust_processor_s_6dd088160d3a57ae"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6dd088160d3a57ae)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6dd088160d3a57ae)]
    fn rust_6dd088160d3a57ae(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6dd088160d3a57ae"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6dd088160d3a57ae(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DD088160D3A57AE,
        GROUP_NAME,
        "count_rust_processor_s_6dd088160d3a57ae"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6dd088160d3a57ae)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6dd088160d3a57ae)]
    fn reference_6dd088160d3a57ae(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6dd088160d3a57ae"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8e43426fa5c7c940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8E43426FA5C7C940,
        GROUP_NAME,
        "count_rust_group_redis_8e43426fa5c7c940"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8e43426fa5c7c940)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8e43426fa5c7c940)]
    fn rust_8e43426fa5c7c940(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8e43426fa5c7c940"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8e43426fa5c7c940(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8E43426FA5C7C940,
        GROUP_NAME,
        "count_rust_group_redis_8e43426fa5c7c940"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8e43426fa5c7c940)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8e43426fa5c7c940)]
    fn reference_8e43426fa5c7c940(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8e43426fa5c7c940"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a676802e8f7f64c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A676802E8F7F64C8,
        GROUP_NAME,
        "count_rust_http_apache_org_a676802e8f7f64c8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a676802e8f7f64c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a676802e8f7f64c8)]
    fn rust_a676802e8f7f64c8(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a676802e8f7f64c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a676802e8f7f64c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A676802E8F7F64C8,
        GROUP_NAME,
        "count_rust_http_apache_org_a676802e8f7f64c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a676802e8f7f64c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a676802e8f7f64c8)]
    fn reference_a676802e8f7f64c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a676802e8f7f64c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc012ca8219b20e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC012CA8219B20E2,
        GROUP_NAME,
        "count_rust_homebrew_cask_cc012ca8219b20e2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc012ca8219b20e2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc012ca8219b20e2)]
    fn rust_cc012ca8219b20e2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc012ca8219b20e2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc012ca8219b20e2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC012CA8219B20E2,
        GROUP_NAME,
        "count_rust_homebrew_cask_cc012ca8219b20e2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc012ca8219b20e2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc012ca8219b20e2)]
    fn reference_cc012ca8219b20e2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc012ca8219b20e2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d10b12c7303097b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D10B12C7303097B8,
        GROUP_NAME,
        "count_rust_http_github_io_d10b12c7303097b8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d10b12c7303097b8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d10b12c7303097b8)]
    fn rust_d10b12c7303097b8(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d10b12c7303097b8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d10b12c7303097b8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D10B12C7303097B8,
        GROUP_NAME,
        "count_rust_http_github_io_d10b12c7303097b8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d10b12c7303097b8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d10b12c7303097b8)]
    fn reference_d10b12c7303097b8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d10b12c7303097b8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d9108e8bd3841fe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D9108E8BD3841FE5,
        GROUP_NAME,
        "count_rust_http_sourceforge_io_d9108e8bd3841fe5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d9108e8bd3841fe5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d9108e8bd3841fe5)]
    fn rust_d9108e8bd3841fe5(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d9108e8bd3841fe5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d9108e8bd3841fe5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D9108E8BD3841FE5,
        GROUP_NAME,
        "count_rust_http_sourceforge_io_d9108e8bd3841fe5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d9108e8bd3841fe5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d9108e8bd3841fe5)]
    fn reference_d9108e8bd3841fe5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d9108e8bd3841fe5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e3e51398aa91729a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E3E51398AA91729A,
        GROUP_NAME,
        "count_rust_git_gitorious_org_e3e51398aa91729a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e3e51398aa91729a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e3e51398aa91729a)]
    fn rust_e3e51398aa91729a(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e3e51398aa91729a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e3e51398aa91729a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E3E51398AA91729A,
        GROUP_NAME,
        "count_rust_git_gitorious_org_e3e51398aa91729a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e3e51398aa91729a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e3e51398aa91729a)]
    fn reference_e3e51398aa91729a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e3e51398aa91729a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a9dc2a2e3ffa87e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A9DC2A2E3FFA87E5,
        GROUP_NAME,
        "count_rust_a_1_s_z_a9dc2a2e3ffa87e5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a9dc2a2e3ffa87e5)]
    fn rust_a9dc2a2e3ffa87e5(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a9dc2a2e3ffa87e5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a9dc2a2e3ffa87e5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A9DC2A2E3FFA87E5,
        GROUP_NAME,
        "count_rust_a_1_s_z_a9dc2a2e3ffa87e5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a9dc2a2e3ffa87e5)]
    fn reference_a9dc2a2e3ffa87e5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a9dc2a2e3ffa87e5"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d5fd2d2a6c1541ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D5FD2D2A6C1541BA,
        GROUP_NAME,
        "count_pcre_http_github_com_git_d5fd2d2a6c1541ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::space_run(args = (8usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::alternating(args = (10usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d5fd2d2a6c1541ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d5fd2d2a6c1541ba)]
    fn native_d5fd2d2a6c1541ba(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d5fd2d2a6c1541ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5fd2d2a6c1541ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5FD2D2A6C1541BA,
        GROUP_NAME,
        "count_rust_http_github_com_git_d5fd2d2a6c1541ba"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5fd2d2a6c1541ba)]
    fn rust_d5fd2d2a6c1541ba(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5fd2d2a6c1541ba"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5fd2d2a6c1541ba(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5FD2D2A6C1541BA,
        GROUP_NAME,
        "count_rust_http_github_com_git_d5fd2d2a6c1541ba"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5fd2d2a6c1541ba)]
    fn reference_d5fd2d2a6c1541ba(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5fd2d2a6c1541ba"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2e6a76195e636999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2E6A76195E636999, GROUP_NAME, "count_rust_s_t_2e6a76195e636999")]
    #[bench::empty(args = (0usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2e6a76195e636999)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2e6a76195e636999)]
    fn rust_2e6a76195e636999(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2e6a76195e636999"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2e6a76195e636999(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2E6A76195E636999,
        GROUP_NAME,
        "count_rust_s_t_2e6a76195e636999"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2e6a76195e636999)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2e6a76195e636999)]
    fn reference_2e6a76195e636999(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2e6a76195e636999"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_95d9e53b8a8853c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_95D9E53B8A8853C8, GROUP_NAME, "count_rust_t_t_95d9e53b8a8853c8")]
    #[bench::empty(args = (0usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_95d9e53b8a8853c8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_95d9e53b8a8853c8)]
    fn rust_95d9e53b8a8853c8(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_95d9e53b8a8853c8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_95d9e53b8a8853c8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_95D9E53B8A8853C8,
        GROUP_NAME,
        "count_rust_t_t_95d9e53b8a8853c8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_95d9e53b8a8853c8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_95d9e53b8a8853c8)]
    fn reference_95d9e53b8a8853c8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_95d9e53b8a8853c8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e6bd3ed872b743ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E6BD3ED872B743FF,
        GROUP_NAME,
        "count_rust_a_svg_s_z_e6bd3ed872b743ff"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e6bd3ed872b743ff)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e6bd3ed872b743ff)]
    fn rust_e6bd3ed872b743ff(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e6bd3ed872b743ff"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e6bd3ed872b743ff(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E6BD3ED872B743FF,
        GROUP_NAME,
        "count_rust_a_svg_s_z_e6bd3ed872b743ff"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e6bd3ed872b743ff)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e6bd3ed872b743ff)]
    fn reference_e6bd3ed872b743ff(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e6bd3ed872b743ff"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_526a1eafb076ce2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_526A1EAFB076CE2A,
        GROUP_NAME,
        "count_rust_n_perl_n_n_526a1eafb076ce2a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_526a1eafb076ce2a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_526a1eafb076ce2a)]
    fn rust_526a1eafb076ce2a(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_526a1eafb076ce2a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_526a1eafb076ce2a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_526A1EAFB076CE2A,
        GROUP_NAME,
        "count_rust_n_perl_n_n_526a1eafb076ce2a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_526a1eafb076ce2a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_526a1eafb076ce2a)]
    fn reference_526a1eafb076ce2a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_526a1eafb076ce2a"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ca02932adbecede5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_CA02932ADBECEDE5,
        GROUP_NAME,
        "count_pcre_s_binary_s_ca02932adbecede5"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ca02932adbecede5)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ca02932adbecede5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ca02932adbecede5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ca02932adbecede5)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ca02932adbecede5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ca02932adbecede5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ca02932adbecede5)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ca02932adbecede5)]
    #[bench::space_run(args = (8usize), setup = setup_native_ca02932adbecede5)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ca02932adbecede5)]
    #[bench::alternating(args = (10usize), setup = setup_native_ca02932adbecede5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ca02932adbecede5)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ca02932adbecede5)]
    fn native_ca02932adbecede5(input: support::Input) -> usize {
        let result = native_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ca02932adbecede5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ca02932adbecede5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CA02932ADBECEDE5,
        GROUP_NAME,
        "count_rust_s_binary_s_ca02932adbecede5"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ca02932adbecede5)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ca02932adbecede5)]
    fn rust_ca02932adbecede5(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ca02932adbecede5"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ca02932adbecede5(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CA02932ADBECEDE5,
        GROUP_NAME,
        "count_rust_s_binary_s_ca02932adbecede5"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ca02932adbecede5)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ca02932adbecede5)]
    fn reference_ca02932adbecede5(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ca02932adbecede5"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_51762477e06b98f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_51762477E06B98F9,
        GROUP_NAME,
        "count_rust_a_s_s_use_51762477e06b98f9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_51762477e06b98f9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_51762477e06b98f9)]
    fn rust_51762477e06b98f9(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_51762477e06b98f9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_51762477e06b98f9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_51762477E06B98F9,
        GROUP_NAME,
        "count_rust_a_s_s_use_51762477e06b98f9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_51762477e06b98f9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_51762477e06b98f9)]
    fn reference_51762477e06b98f9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_51762477e06b98f9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_466682303a7af155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_466682303A7AF155, GROUP_NAME, "count_rust_s_466682303a7af155")]
    #[bench::empty(args = (0usize), setup = setup_rust_466682303a7af155)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_466682303a7af155)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_466682303a7af155)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_466682303a7af155)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_466682303a7af155)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_466682303a7af155)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_466682303a7af155)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_466682303a7af155)]
    #[bench::space_run(args = (8usize), setup = setup_rust_466682303a7af155)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_466682303a7af155)]
    #[bench::alternating(args = (10usize), setup = setup_rust_466682303a7af155)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_466682303a7af155)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_466682303a7af155)]
    fn rust_466682303a7af155(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_466682303a7af155"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_466682303a7af155(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_466682303A7AF155,
        GROUP_NAME,
        "count_rust_s_466682303a7af155"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_466682303a7af155)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_466682303a7af155)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_466682303a7af155)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_466682303a7af155)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_466682303a7af155)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_466682303a7af155)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_466682303a7af155)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_466682303a7af155)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_466682303a7af155)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_466682303a7af155)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_466682303a7af155)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_466682303a7af155)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_466682303a7af155)]
    fn reference_466682303a7af155(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_466682303a7af155"
        );
        std::hint::black_box(result)
    }
    fn setup_native_868dced173930605(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_868DCED173930605,
        GROUP_NAME,
        "count_pcre_python_d_d_868dced173930605"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_868dced173930605)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_868dced173930605)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_868dced173930605)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_868dced173930605)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_868dced173930605)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_868dced173930605)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_868dced173930605)]
    #[bench::zero_run(args = (7usize), setup = setup_native_868dced173930605)]
    #[bench::space_run(args = (8usize), setup = setup_native_868dced173930605)]
    #[bench::newline_run(args = (9usize), setup = setup_native_868dced173930605)]
    #[bench::alternating(args = (10usize), setup = setup_native_868dced173930605)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_868dced173930605)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_868dced173930605)]
    fn native_868dced173930605(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_868dced173930605"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_868dced173930605(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_868DCED173930605,
        GROUP_NAME,
        "count_rust_python_d_d_868dced173930605"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_868dced173930605)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_868dced173930605)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_868dced173930605)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_868dced173930605)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_868dced173930605)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_868dced173930605)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_868dced173930605)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_868dced173930605)]
    #[bench::space_run(args = (8usize), setup = setup_rust_868dced173930605)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_868dced173930605)]
    #[bench::alternating(args = (10usize), setup = setup_rust_868dced173930605)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_868dced173930605)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_868dced173930605)]
    fn rust_868dced173930605(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_868dced173930605"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_868dced173930605(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_868DCED173930605,
        GROUP_NAME,
        "count_rust_python_d_d_868dced173930605"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_868dced173930605)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_868dced173930605)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_868dced173930605)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_868dced173930605)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_868dced173930605)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_868dced173930605)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_868dced173930605)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_868dced173930605)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_868dced173930605)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_868dced173930605)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_868dced173930605)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_868dced173930605)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_868dced173930605)]
    fn reference_868dced173930605(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_868dced173930605"
        );
        std::hint::black_box(result)
    }
    fn setup_native_15ae9bdeab6d5432(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_15AE9BDEAB6D5432,
        GROUP_NAME,
        "count_pcre_i_should_not_see_15ae9bdeab6d5432"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::zero_run(args = (7usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::space_run(args = (8usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::newline_run(args = (9usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::alternating(args = (10usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_15ae9bdeab6d5432)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_15ae9bdeab6d5432)]
    fn native_15ae9bdeab6d5432(input: support::Input) -> usize {
        let result = native_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_15ae9bdeab6d5432"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_15ae9bdeab6d5432(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_15AE9BDEAB6D5432,
        GROUP_NAME,
        "count_rust_i_should_not_see_15ae9bdeab6d5432"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::space_run(args = (8usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::alternating(args = (10usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_15ae9bdeab6d5432)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_15ae9bdeab6d5432)]
    fn rust_15ae9bdeab6d5432(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_15ae9bdeab6d5432"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_15ae9bdeab6d5432(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_15AE9BDEAB6D5432,
        GROUP_NAME,
        "count_rust_i_should_not_see_15ae9bdeab6d5432"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_15ae9bdeab6d5432)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_15ae9bdeab6d5432)]
    fn reference_15ae9bdeab6d5432(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_15ae9bdeab6d5432"
        );
        std::hint::black_box(result)
    }
    fn setup_native_6ea7741de5d3fa29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_6EA7741DE5D3FA29,
        GROUP_NAME,
        "count_pcre_i_should_not_see_6ea7741de5d3fa29"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::zero_run(args = (7usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::space_run(args = (8usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::newline_run(args = (9usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::alternating(args = (10usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_6ea7741de5d3fa29)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_6ea7741de5d3fa29)]
    fn native_6ea7741de5d3fa29(input: support::Input) -> usize {
        let result = native_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_6ea7741de5d3fa29"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6ea7741de5d3fa29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6EA7741DE5D3FA29,
        GROUP_NAME,
        "count_rust_i_should_not_see_6ea7741de5d3fa29"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6ea7741de5d3fa29)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6ea7741de5d3fa29)]
    fn rust_6ea7741de5d3fa29(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6ea7741de5d3fa29"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6ea7741de5d3fa29(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6EA7741DE5D3FA29,
        GROUP_NAME,
        "count_rust_i_should_not_see_6ea7741de5d3fa29"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6ea7741de5d3fa29)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6ea7741de5d3fa29)]
    fn reference_6ea7741de5d3fa29(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6ea7741de5d3fa29"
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
                criterion::BenchmarkId::new(NATIVE_9732598DB0EBDCDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9732598db0ebdcdc(regime);
                    bencher.iter(|| native_9732598db0ebdcdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9732598DB0EBDCDC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9732598db0ebdcdc(regime);
                    bencher.iter(|| rust_9732598db0ebdcdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9732598DB0EBDCDC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9732598db0ebdcdc(regime);
                    bencher.iter(|| reference_9732598db0ebdcdc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0509841B41BFA99D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0509841b41bfa99d(regime);
                    bencher.iter(|| rust_0509841b41bfa99d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0509841B41BFA99D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0509841b41bfa99d(regime);
                    bencher.iter(|| reference_0509841b41bfa99d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ECC49EF741B8E621.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ecc49ef741b8e621(regime);
                    bencher.iter(|| rust_ecc49ef741b8e621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ECC49EF741B8E621.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ecc49ef741b8e621(regime);
                    bencher.iter(|| reference_ecc49ef741b8e621(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_2E5EC78C0EFEB16D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_2e5ec78c0efeb16d(regime);
                    bencher.iter(|| native_2e5ec78c0efeb16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E5EC78C0EFEB16D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e5ec78c0efeb16d(regime);
                    bencher.iter(|| rust_2e5ec78c0efeb16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E5EC78C0EFEB16D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e5ec78c0efeb16d(regime);
                    bencher.iter(|| reference_2e5ec78c0efeb16d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EAC414D7D6BA9E42.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eac414d7d6ba9e42(regime);
                    bencher.iter(|| rust_eac414d7d6ba9e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EAC414D7D6BA9E42.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eac414d7d6ba9e42(regime);
                    bencher.iter(|| reference_eac414d7d6ba9e42(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6F0DB3208DA67F3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6f0db3208da67f3a(regime);
                    bencher.iter(|| native_6f0db3208da67f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6F0DB3208DA67F3A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6f0db3208da67f3a(regime);
                    bencher.iter(|| rust_6f0db3208da67f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6F0DB3208DA67F3A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6f0db3208da67f3a(regime);
                    bencher.iter(|| reference_6f0db3208da67f3a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_65B74188C5702B06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_65b74188c5702b06(regime);
                    bencher.iter(|| native_65b74188c5702b06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65B74188C5702B06.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65b74188c5702b06(regime);
                    bencher.iter(|| rust_65b74188c5702b06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65B74188C5702B06.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65b74188c5702b06(regime);
                    bencher.iter(|| reference_65b74188c5702b06(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_8420F8913636BA39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_8420f8913636ba39(regime);
                    bencher.iter(|| native_8420f8913636ba39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8420F8913636BA39.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8420f8913636ba39(regime);
                    bencher.iter(|| rust_8420f8913636ba39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8420F8913636BA39.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8420f8913636ba39(regime);
                    bencher.iter(|| reference_8420f8913636ba39(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_9438BB70CE815A71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_9438bb70ce815a71(regime);
                    bencher.iter(|| native_9438bb70ce815a71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_9438BB70CE815A71.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_9438bb70ce815a71(regime);
                    bencher.iter(|| rust_9438bb70ce815a71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_9438BB70CE815A71.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_9438bb70ce815a71(regime);
                    bencher.iter(|| reference_9438bb70ce815a71(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_F3C2C41A8AE90D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_f3c2c41a8ae90d5c(regime);
                    bencher.iter(|| native_f3c2c41a8ae90d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F3C2C41A8AE90D5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f3c2c41a8ae90d5c(regime);
                    bencher.iter(|| rust_f3c2c41a8ae90d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F3C2C41A8AE90D5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f3c2c41a8ae90d5c(regime);
                    bencher.iter(|| reference_f3c2c41a8ae90d5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1B46014A46985575.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1b46014a46985575(regime);
                    bencher.iter(|| rust_1b46014a46985575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1B46014A46985575.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1b46014a46985575(regime);
                    bencher.iter(|| reference_1b46014a46985575(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1DEE2CFD1ECBF388.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1dee2cfd1ecbf388(regime);
                    bencher.iter(|| rust_1dee2cfd1ecbf388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1DEE2CFD1ECBF388.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1dee2cfd1ecbf388(regime);
                    bencher.iter(|| reference_1dee2cfd1ecbf388(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_44C701F9BE567D8C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_44c701f9be567d8c(regime);
                    bencher.iter(|| rust_44c701f9be567d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_44C701F9BE567D8C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_44c701f9be567d8c(regime);
                    bencher.iter(|| reference_44c701f9be567d8c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DD088160D3A57AE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6dd088160d3a57ae(regime);
                    bencher.iter(|| rust_6dd088160d3a57ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DD088160D3A57AE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6dd088160d3a57ae(regime);
                    bencher.iter(|| reference_6dd088160d3a57ae(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8E43426FA5C7C940.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8e43426fa5c7c940(regime);
                    bencher.iter(|| rust_8e43426fa5c7c940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8E43426FA5C7C940.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8e43426fa5c7c940(regime);
                    bencher.iter(|| reference_8e43426fa5c7c940(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A676802E8F7F64C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a676802e8f7f64c8(regime);
                    bencher.iter(|| rust_a676802e8f7f64c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A676802E8F7F64C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a676802e8f7f64c8(regime);
                    bencher.iter(|| reference_a676802e8f7f64c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC012CA8219B20E2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc012ca8219b20e2(regime);
                    bencher.iter(|| rust_cc012ca8219b20e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC012CA8219B20E2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc012ca8219b20e2(regime);
                    bencher.iter(|| reference_cc012ca8219b20e2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D10B12C7303097B8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d10b12c7303097b8(regime);
                    bencher.iter(|| rust_d10b12c7303097b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D10B12C7303097B8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d10b12c7303097b8(regime);
                    bencher.iter(|| reference_d10b12c7303097b8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D9108E8BD3841FE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d9108e8bd3841fe5(regime);
                    bencher.iter(|| rust_d9108e8bd3841fe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D9108E8BD3841FE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d9108e8bd3841fe5(regime);
                    bencher.iter(|| reference_d9108e8bd3841fe5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E3E51398AA91729A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e3e51398aa91729a(regime);
                    bencher.iter(|| rust_e3e51398aa91729a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E3E51398AA91729A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e3e51398aa91729a(regime);
                    bencher.iter(|| reference_e3e51398aa91729a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A9DC2A2E3FFA87E5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a9dc2a2e3ffa87e5(regime);
                    bencher.iter(|| rust_a9dc2a2e3ffa87e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A9DC2A2E3FFA87E5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a9dc2a2e3ffa87e5(regime);
                    bencher.iter(|| reference_a9dc2a2e3ffa87e5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D5FD2D2A6C1541BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d5fd2d2a6c1541ba(regime);
                    bencher.iter(|| native_d5fd2d2a6c1541ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5FD2D2A6C1541BA.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5fd2d2a6c1541ba(regime);
                    bencher.iter(|| rust_d5fd2d2a6c1541ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5FD2D2A6C1541BA.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5fd2d2a6c1541ba(regime);
                    bencher.iter(|| reference_d5fd2d2a6c1541ba(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2E6A76195E636999.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2e6a76195e636999(regime);
                    bencher.iter(|| rust_2e6a76195e636999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2E6A76195E636999.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2e6a76195e636999(regime);
                    bencher.iter(|| reference_2e6a76195e636999(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_95D9E53B8A8853C8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_95d9e53b8a8853c8(regime);
                    bencher.iter(|| rust_95d9e53b8a8853c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_95D9E53B8A8853C8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_95d9e53b8a8853c8(regime);
                    bencher.iter(|| reference_95d9e53b8a8853c8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E6BD3ED872B743FF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e6bd3ed872b743ff(regime);
                    bencher.iter(|| rust_e6bd3ed872b743ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E6BD3ED872B743FF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e6bd3ed872b743ff(regime);
                    bencher.iter(|| reference_e6bd3ed872b743ff(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_526A1EAFB076CE2A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_526a1eafb076ce2a(regime);
                    bencher.iter(|| rust_526a1eafb076ce2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_526A1EAFB076CE2A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_526a1eafb076ce2a(regime);
                    bencher.iter(|| reference_526a1eafb076ce2a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_CA02932ADBECEDE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ca02932adbecede5(regime);
                    bencher.iter(|| native_ca02932adbecede5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CA02932ADBECEDE5.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ca02932adbecede5(regime);
                    bencher.iter(|| rust_ca02932adbecede5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CA02932ADBECEDE5.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ca02932adbecede5(regime);
                    bencher.iter(|| reference_ca02932adbecede5(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_51762477E06B98F9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_51762477e06b98f9(regime);
                    bencher.iter(|| rust_51762477e06b98f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_51762477E06B98F9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_51762477e06b98f9(regime);
                    bencher.iter(|| reference_51762477e06b98f9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_466682303A7AF155.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_466682303a7af155(regime);
                    bencher.iter(|| rust_466682303a7af155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_466682303A7AF155.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_466682303a7af155(regime);
                    bencher.iter(|| reference_466682303a7af155(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_868DCED173930605.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_868dced173930605(regime);
                    bencher.iter(|| native_868dced173930605(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_868DCED173930605.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_868dced173930605(regime);
                    bencher.iter(|| rust_868dced173930605(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_868DCED173930605.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_868dced173930605(regime);
                    bencher.iter(|| reference_868dced173930605(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_15AE9BDEAB6D5432.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_15ae9bdeab6d5432(regime);
                    bencher.iter(|| native_15ae9bdeab6d5432(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_15AE9BDEAB6D5432.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_15ae9bdeab6d5432(regime);
                    bencher.iter(|| rust_15ae9bdeab6d5432(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_15AE9BDEAB6D5432.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_15ae9bdeab6d5432(regime);
                    bencher.iter(|| reference_15ae9bdeab6d5432(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_6EA7741DE5D3FA29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_6ea7741de5d3fa29(regime);
                    bencher.iter(|| native_6ea7741de5d3fa29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6EA7741DE5D3FA29.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6ea7741de5d3fa29(regime);
                    bencher.iter(|| rust_6ea7741de5d3fa29(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6EA7741DE5D3FA29.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6ea7741de5d3fa29(regime);
                    bencher.iter(|| reference_6ea7741de5d3fa29(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [NATIVE_9732598DB0EBDCDC , RUST_9732598DB0EBDCDC , REFERENCE_9732598DB0EBDCDC , RUST_0509841B41BFA99D , REFERENCE_0509841B41BFA99D , RUST_ECC49EF741B8E621 , REFERENCE_ECC49EF741B8E621 , NATIVE_2E5EC78C0EFEB16D , RUST_2E5EC78C0EFEB16D , REFERENCE_2E5EC78C0EFEB16D , RUST_EAC414D7D6BA9E42 , REFERENCE_EAC414D7D6BA9E42 , NATIVE_6F0DB3208DA67F3A , RUST_6F0DB3208DA67F3A , REFERENCE_6F0DB3208DA67F3A , NATIVE_65B74188C5702B06 , RUST_65B74188C5702B06 , REFERENCE_65B74188C5702B06 , NATIVE_8420F8913636BA39 , RUST_8420F8913636BA39 , REFERENCE_8420F8913636BA39 , NATIVE_9438BB70CE815A71 , RUST_9438BB70CE815A71 , REFERENCE_9438BB70CE815A71 , NATIVE_F3C2C41A8AE90D5C , RUST_F3C2C41A8AE90D5C , REFERENCE_F3C2C41A8AE90D5C , RUST_1B46014A46985575 , REFERENCE_1B46014A46985575 , RUST_1DEE2CFD1ECBF388 , REFERENCE_1DEE2CFD1ECBF388 , RUST_44C701F9BE567D8C , REFERENCE_44C701F9BE567D8C , RUST_6DD088160D3A57AE , REFERENCE_6DD088160D3A57AE , RUST_8E43426FA5C7C940 , REFERENCE_8E43426FA5C7C940 , RUST_A676802E8F7F64C8 , REFERENCE_A676802E8F7F64C8 , RUST_CC012CA8219B20E2 , REFERENCE_CC012CA8219B20E2 , RUST_D10B12C7303097B8 , REFERENCE_D10B12C7303097B8 , RUST_D9108E8BD3841FE5 , REFERENCE_D9108E8BD3841FE5 , RUST_E3E51398AA91729A , REFERENCE_E3E51398AA91729A , RUST_A9DC2A2E3FFA87E5 , REFERENCE_A9DC2A2E3FFA87E5 , NATIVE_D5FD2D2A6C1541BA , RUST_D5FD2D2A6C1541BA , REFERENCE_D5FD2D2A6C1541BA , RUST_2E6A76195E636999 , REFERENCE_2E6A76195E636999 , RUST_95D9E53B8A8853C8 , REFERENCE_95D9E53B8A8853C8 , RUST_E6BD3ED872B743FF , REFERENCE_E6BD3ED872B743FF , RUST_526A1EAFB076CE2A , REFERENCE_526A1EAFB076CE2A , NATIVE_CA02932ADBECEDE5 , RUST_CA02932ADBECEDE5 , REFERENCE_CA02932ADBECEDE5 , RUST_51762477E06B98F9 , REFERENCE_51762477E06B98F9 , RUST_466682303A7AF155 , REFERENCE_466682303A7AF155 , NATIVE_868DCED173930605 , RUST_868DCED173930605 , REFERENCE_868DCED173930605 , NATIVE_15AE9BDEAB6D5432 , RUST_15AE9BDEAB6D5432 , REFERENCE_15AE9BDEAB6D5432 , NATIVE_6EA7741DE5D3FA29 , RUST_6EA7741DE5D3FA29 , REFERENCE_6EA7741DE5D3FA29] , } , } ,);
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
