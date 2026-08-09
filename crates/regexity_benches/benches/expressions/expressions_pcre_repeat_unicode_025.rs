//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_025";
regexity::regex!(
    Native0,
    "\\[bitconverter\\]::toint32\\(\\$\\w{1,64}\\[0x0c..0x0f\\][\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0\\)[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}0xcc\\x3b",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "\\[bitconverter\\]::toint32\\(\\$\\w{1,64}\\[0x0c..0x0f\\][\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0\\)[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}0xcc\\x3b",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "\\(tag.*?(\\S+\\@\\S+).*?\\)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "\\(tag.*?(\\S+\\@\\S+).*?\\)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "KDE neon .*?([\\d.]+)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "KDE neon .*?([\\d.]+)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "<!--[\\s\\S]*?-->", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "<!--[\\s\\S]*?-->", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "<!-- SPEC_TEST_MATRIX_START -->.*?<!-- SPEC_TEST_MATRIX_END -->",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "<!-- SPEC_TEST_MATRIX_START -->.*?<!-- SPEC_TEST_MATRIX_END -->",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "<esi\\:remove>.*?</esi\\:remove>", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "<esi\\:remove>.*?</esi\\:remove>", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "Microsoft(?:.*?)Outlook 1[2-4]\\.", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "Microsoft(?:.*?)Outlook 1[2-4]\\.", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(
    Native7,
    "\\.php\\?.*?\\:[a-zA-Z0-9\\:]{6,}?\\&.*?\\&",
    dialect = Pcre
);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(
    Rust7,
    "\\.php\\?.*?\\:[a-zA-Z0-9\\:]{6,}?\\&.*?\\&",
    dialect = Rust
);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\n[\\s\\t]*?namespace\\s", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\n[\\s\\t]*?namespace\\s", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "\\n[\\s\\t]*?namespace\\s.*?;", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "\\n[\\s\\t]*?namespace\\s.*?;", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "url\\(\\s*([^)]+?)\\s*\\)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "url\\(\\s*([^)]+?)\\s*\\)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "test_file:\\s*(\\S+)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "test_file:\\s*(\\S+)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\{\\s*([^}]+)\\s*\\}", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\{\\s*([^}]+)\\s*\\}", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(Native13, "\\*\\[\\s*(\\d+)\\s*\\]\\*", dialect = Pcre);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, "\\*\\[\\s*(\\d+)\\s*\\]\\*", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "\\ntype:\\s*(\\w+)\\s*\\n", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "\\ntype:\\s*(\\w+)\\s*\\n", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "\\nuuid:\\s*(\\w+)\\s*\\n", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "\\nuuid:\\s*(\\w+)\\s*\\n", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(
    Native16,
    "mysql_version_eq\\(\\s*(\\d+)\\s*,\\s*(\\d+)\\s*\\)",
    dialect = Pcre
);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(
    Rust16,
    "mysql_version_eq\\(\\s*(\\d+)\\s*,\\s*(\\d+)\\s*\\)",
    dialect = Rust
);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(
    Native17,
    "\\|\\s*([\\d\\.]+)\\s*\\|[^|]*\\|[^|]*\\|\\s*Supported\\s*\\|",
    dialect = Pcre
);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(
    Rust17,
    "\\|\\s*([\\d\\.]+)\\s*\\|[^|]*\\|[^|]*\\|\\s*Supported\\s*\\|",
    dialect = Rust
);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "style=\"width:\\s*(\\d+)px;\"", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "style=\"width:\\s*(\\d+)px;\"", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\{\\s*(.*?)\\s*\\}", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\{\\s*(.*?)\\s*\\}", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "--FILE--\\s*(.*?)\\n--[A-Z]+--", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "--FILE--\\s*(.*?)\\n--[A-Z]+--", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "description:\\s*(.*)", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "description:\\s*(.*)", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "\\# http://www\\.prestashop\\.com - http://www\\.prestashop\\.com/forums\\s*(.*)<IfModule mod_rewrite\\.c>",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "\\# http://www\\.prestashop\\.com - http://www\\.prestashop\\.com/forums\\s*(.*)<IfModule mod_rewrite\\.c>",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "(?ms)```\\w*(.*)```", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "(?ms)```\\w*(.*)```", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(
    Native24,
    "SQLSTATE\\[23000\\]:.*(1452).*a foreign key constraint",
    dialect = Pcre
);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(
    Rust24,
    "SQLSTATE\\[23000\\]:.*(1452).*a foreign key constraint",
    dialect = Rust
);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "</option>\\s*", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "</option>\\s*", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "</figcaption>\\s*", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "</figcaption>\\s*", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "TheMuppets/proprietary_vendor_.*", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "TheMuppets/proprietary_vendor_.*", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "muppets,muppets_.*", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "muppets,muppets_.*", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "Fedora Linux Rawhide[.\\dn]*", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "Fedora Linux Rawhide[.\\dn]*", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(Native30, ";[\\s\\r\\n\\t]*", dialect = Pcre);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(Rust30, ";[\\s\\r\\n\\t]*", dialect = Rust);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(Native31, "&date=[^&#]*", dialect = Pcre);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(Rust31, "&date=[^&#]*", dialect = Rust);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 7433usize,
        id: "34238aec048a3845",
        pattern: "\\[bitconverter\\]::toint32\\(\\$\\w{1,64}\\[0x0c..0x0f\\][\\x09\\x20]{0,32},[\\x09\\x20]{0,32}0\\)[\\x09\\x20]{0,32}\\+[\\x09\\x20]{0,32}0xcc\\x3b",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_solarwinds_sunburst.yar",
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
        index: 6547usize,
        id: "633d7a9eb8b4179f",
        pattern: "\\(tag.*?(\\S+\\@\\S+).*?\\)",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/git-archimport.perl",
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
        index: 4919usize,
        id: "88d62eb89652940a",
        pattern: "KDE neon .*?([\\d.]+)",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 4208usize,
        id: "2838504d87a79a41",
        pattern: "<!--[\\s\\S]*?-->",
        engine: "PHP PCRE2",
        url: "https://github.com/getgrav/grav/blob/893845561609a74f92cc08a2dd6ed458bcf3734c/system/src/Grav/Common/Twig/Extension/GravExtension.php",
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
        index: 4200usize,
        id: "4b045198c172e285",
        pattern: "<!-- SPEC_TEST_MATRIX_START -->.*?<!-- SPEC_TEST_MATRIX_END -->",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_specifications.pl",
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
        index: 4390usize,
        id: "e22b5255d290d8fb",
        pattern: "<esi\\:remove>.*?</esi\\:remove>",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/HttpKernel/HttpCache/Esi.php",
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
        index: 4977usize,
        id: "62efadfba0de6679",
        pattern: "Microsoft(?:.*?)Outlook 1[2-4]\\.",
        engine: "Perl Regexp",
        url: "https://github.com/bestpractical/rt/blob/9bfed949a4e5cff52260fac4493723c74819ee74/lib/RT/EmailParser.pm",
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
        index: 6762usize,
        id: "3345e31febc42a07",
        pattern: "\\.php\\?.*?\\:[a-zA-Z0-9\\:]{6,}?\\&.*?\\&",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/exploit_kits/EK_Blackhole.yar",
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
        index: 8076usize,
        id: "5ebefa3f70f86bcb",
        pattern: "\\n[\\s\\t]*?namespace\\s",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 8077usize,
        id: "d0ec3abb1ca9a191",
        pattern: "\\n[\\s\\t]*?namespace\\s.*?;",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 13857usize,
        id: "61140e61c5b9a3f3",
        pattern: "url\\(\\s*([^)]+?)\\s*\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Content/Media/File/SvgContentValidator.php",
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
        index: 13804usize,
        id: "228b3b94f9650008",
        pattern: "test_file:\\s*(\\S+)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/audit_specifications.pl",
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
        index: 8499usize,
        id: "1f8635a17c600076",
        pattern: "\\{\\s*([^}]+)\\s*\\}",
        engine: "Ruby Onigmo",
        url: "https://github.com/puppetlabs/puppet/blob/e227c27540975c25aa22d533a52424a9d2fc886a/lib/puppet/settings/config_file.rb",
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
        index: 6569usize,
        id: "7eadabaa4ebb99a7",
        pattern: "\\*\\[\\s*(\\d+)\\s*\\]\\*",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Search/HSP/ModelHSP.pm",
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
        index: 8102usize,
        id: "a377f2d62bfd031c",
        pattern: "\\ntype:\\s*(\\w+)\\s*\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/tailor/classes/Blueprint.php",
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
        index: 8103usize,
        id: "dc0c9e805b5b4347",
        pattern: "\\nuuid:\\s*(\\w+)\\s*\\n",
        engine: "PHP PCRE2",
        url: "https://github.com/octobercms/october/blob/22c0725ad6f2de7bcbf01745decdcd0c67338f62/modules/tailor/classes/Blueprint.php",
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
        index: 13571usize,
        id: "94069238222f4798",
        pattern: "mysql_version_eq\\(\\s*(\\d+)\\s*,\\s*(\\d+)\\s*\\)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/sync_eol_dates.pl",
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
        index: 8555usize,
        id: "fc3fd94b12a7a739",
        pattern: "\\|\\s*([\\d\\.]+)\\s*\\|[^|]*\\|[^|]*\\|\\s*Supported\\s*\\|",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/get_supported_envs.pl",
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
        index: 13778usize,
        id: "7b6cd835ddaa9d09",
        pattern: "style=\"width:\\s*(\\d+)px;\"",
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
        index: 8498usize,
        id: "428414b0b7f1dd27",
        pattern: "\\{\\s*(.*?)\\s*\\}",
        engine: "PHP PCRE2",
        url: "https://github.com/laravel/framework/blob/bdc52237f0b7999916e5f09dd179e3f415762dd0/src/Illuminate/Console/Parser.php",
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
        index: 3337usize,
        id: "4b83f7401f6218e9",
        pattern: "--FILE--\\s*(.*?)\\n--[A-Z]+--",
        engine: "PHP PCRE2",
        url: "https://github.com/nikic/PHP-Parser/blob/1aa08bf07171e5237490f05e9db648f50abfce0a/test_old/run.php",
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
        index: 13208usize,
        id: "4ab24a1378cabe9d",
        pattern: "description:\\s*(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/major/MySQLTuner-perl/blob/7282fbaadda399e32dafda7e4f55e4b57d8596d8/build/doc_sync.pl",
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
        index: 6234usize,
        id: "387d30b50e3726a7",
        pattern: "\\# http://www\\.prestashop\\.com - http://www\\.prestashop\\.com/forums\\s*(.*)<IfModule mod_rewrite\\.c>",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Tools.php",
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
        index: 1707usize,
        id: "5877030d3863fc37",
        pattern: "(?ms)```\\w*(.*)```",
        engine: "Rust fancy-regex",
        url: "https://github.com/sigoden/aichat/blob/82976d349ad97ac9aae0655ad631dace5e2a6385/src/utils/mod.rs#L37",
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
        index: 5136usize,
        id: "6de18f1de873bc87",
        pattern: "SQLSTATE\\[23000\\]:.*(1452).*a foreign key constraint",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/Migration/MigrationRuntime.php",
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
        index: 4284usize,
        id: "4fd88e7d4c8f4922",
        pattern: "</option>\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 4283usize,
        id: "55a84af50f44395b",
        pattern: "</figcaption>\\s*",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 5196usize,
        id: "6876e44d8511a9ce",
        pattern: "TheMuppets/proprietary_vendor_.*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/TheMuppets/manifests/blob/f9108af2cace5e268733bc8fcc67387b9e244eb3/manifest.xsd",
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
        index: 13567usize,
        id: "89fcd2d19bb81c44",
        pattern: "muppets,muppets_.*",
        engine: "W3C XML Schema regex",
        url: "https://github.com/TheMuppets/manifests/blob/f9108af2cace5e268733bc8fcc67387b9e244eb3/manifest.xsd",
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
        index: 4840usize,
        id: "ab92f1c99489519a",
        pattern: "Fedora Linux Rawhide[.\\dn]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/dev-cmd/formula-analytics.rb",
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
        index: 4193usize,
        id: "b070e2ef2cc84021",
        pattern: ";[\\s\\r\\n\\t]*",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_message_part.php",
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
        index: 458usize,
        id: "ff62a1f76ada88d9",
        pattern: "&date=[^&#]*",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/GeoIp2/GeoIP2AutoUpdater.php",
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
    fn setup_rust_34238aec048a3845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34238AEC048A3845,
        GROUP_NAME,
        "count_rust_bitconverter_toint32_w_1_34238aec048a3845"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34238aec048a3845)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34238aec048a3845)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34238aec048a3845)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34238aec048a3845)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34238aec048a3845)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34238aec048a3845)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34238aec048a3845)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34238aec048a3845)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34238aec048a3845)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34238aec048a3845)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34238aec048a3845)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34238aec048a3845)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34238aec048a3845)]
    fn rust_34238aec048a3845(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34238aec048a3845"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34238aec048a3845(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34238AEC048A3845,
        GROUP_NAME,
        "count_rust_bitconverter_toint32_w_1_34238aec048a3845"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34238aec048a3845)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34238aec048a3845)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34238aec048a3845)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34238aec048a3845)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34238aec048a3845)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34238aec048a3845)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34238aec048a3845)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34238aec048a3845)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34238aec048a3845)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34238aec048a3845)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34238aec048a3845)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34238aec048a3845)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34238aec048a3845)]
    fn reference_34238aec048a3845(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34238aec048a3845"
        );
        std::hint::black_box(result)
    }
    fn setup_native_633d7a9eb8b4179f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_633D7A9EB8B4179F,
        GROUP_NAME,
        "count_pcre_tag_s_s_633d7a9eb8b4179f"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::zero_run(args = (7usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::space_run(args = (8usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::newline_run(args = (9usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::alternating(args = (10usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_633d7a9eb8b4179f)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_633d7a9eb8b4179f)]
    fn native_633d7a9eb8b4179f(input: support::Input) -> usize {
        let result = native_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_633d7a9eb8b4179f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_633d7a9eb8b4179f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_633D7A9EB8B4179F,
        GROUP_NAME,
        "count_rust_tag_s_s_633d7a9eb8b4179f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_633d7a9eb8b4179f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_633d7a9eb8b4179f)]
    fn rust_633d7a9eb8b4179f(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_633d7a9eb8b4179f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_633d7a9eb8b4179f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_633D7A9EB8B4179F,
        GROUP_NAME,
        "count_rust_tag_s_s_633d7a9eb8b4179f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_633d7a9eb8b4179f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_633d7a9eb8b4179f)]
    fn reference_633d7a9eb8b4179f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_633d7a9eb8b4179f"
        );
        std::hint::black_box(result)
    }
    fn setup_native_88d62eb89652940a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_88D62EB89652940A,
        GROUP_NAME,
        "count_pcre_kde_neon_d_88d62eb89652940a"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_88d62eb89652940a)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_88d62eb89652940a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_88d62eb89652940a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_88d62eb89652940a)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_88d62eb89652940a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_88d62eb89652940a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_88d62eb89652940a)]
    #[bench::zero_run(args = (7usize), setup = setup_native_88d62eb89652940a)]
    #[bench::space_run(args = (8usize), setup = setup_native_88d62eb89652940a)]
    #[bench::newline_run(args = (9usize), setup = setup_native_88d62eb89652940a)]
    #[bench::alternating(args = (10usize), setup = setup_native_88d62eb89652940a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_88d62eb89652940a)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_88d62eb89652940a)]
    fn native_88d62eb89652940a(input: support::Input) -> usize {
        let result = native_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_88d62eb89652940a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_88d62eb89652940a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_88D62EB89652940A,
        GROUP_NAME,
        "count_rust_kde_neon_d_88d62eb89652940a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_88d62eb89652940a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_88d62eb89652940a)]
    fn rust_88d62eb89652940a(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_88d62eb89652940a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_88d62eb89652940a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_88D62EB89652940A,
        GROUP_NAME,
        "count_rust_kde_neon_d_88d62eb89652940a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_88d62eb89652940a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_88d62eb89652940a)]
    fn reference_88d62eb89652940a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_88d62eb89652940a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2838504d87a79a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_2838504D87A79A41, GROUP_NAME, "count_rust_s_s_2838504d87a79a41")]
    #[bench::empty(args = (0usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2838504d87a79a41)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2838504d87a79a41)]
    fn rust_2838504d87a79a41(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2838504d87a79a41"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2838504d87a79a41(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2838504D87A79A41,
        GROUP_NAME,
        "count_rust_s_s_2838504d87a79a41"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2838504d87a79a41)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2838504d87a79a41)]
    fn reference_2838504d87a79a41(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2838504d87a79a41"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b045198c172e285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B045198C172E285,
        GROUP_NAME,
        "count_rust_spec_test_matrix_start_4b045198c172e285"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b045198c172e285)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b045198c172e285)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b045198c172e285)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b045198c172e285)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b045198c172e285)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b045198c172e285)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b045198c172e285)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b045198c172e285)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b045198c172e285)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b045198c172e285)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b045198c172e285)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b045198c172e285)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b045198c172e285)]
    fn rust_4b045198c172e285(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b045198c172e285"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b045198c172e285(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B045198C172E285,
        GROUP_NAME,
        "count_rust_spec_test_matrix_start_4b045198c172e285"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b045198c172e285)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b045198c172e285)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b045198c172e285)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b045198c172e285)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b045198c172e285)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b045198c172e285)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b045198c172e285)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b045198c172e285)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b045198c172e285)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b045198c172e285)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b045198c172e285)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b045198c172e285)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b045198c172e285)]
    fn reference_4b045198c172e285(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b045198c172e285"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e22b5255d290d8fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E22B5255D290D8FB,
        GROUP_NAME,
        "count_rust_esi_remove_esi_remove_e22b5255d290d8fb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e22b5255d290d8fb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e22b5255d290d8fb)]
    fn rust_e22b5255d290d8fb(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e22b5255d290d8fb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e22b5255d290d8fb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E22B5255D290D8FB,
        GROUP_NAME,
        "count_rust_esi_remove_esi_remove_e22b5255d290d8fb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e22b5255d290d8fb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e22b5255d290d8fb)]
    fn reference_e22b5255d290d8fb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e22b5255d290d8fb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_62efadfba0de6679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_62EFADFBA0DE6679,
        GROUP_NAME,
        "count_rust_microsoft_outlook_1_2_62efadfba0de6679"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::space_run(args = (8usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::alternating(args = (10usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_62efadfba0de6679)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_62efadfba0de6679)]
    fn rust_62efadfba0de6679(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_62efadfba0de6679"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_62efadfba0de6679(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_62EFADFBA0DE6679,
        GROUP_NAME,
        "count_rust_microsoft_outlook_1_2_62efadfba0de6679"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_62efadfba0de6679)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_62efadfba0de6679)]
    fn reference_62efadfba0de6679(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_62efadfba0de6679"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3345e31febc42a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3345E31FEBC42A07,
        GROUP_NAME,
        "count_rust_php_a_za_z0_3345e31febc42a07"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3345e31febc42a07)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3345e31febc42a07)]
    fn rust_3345e31febc42a07(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3345e31febc42a07"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3345e31febc42a07(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3345E31FEBC42A07,
        GROUP_NAME,
        "count_rust_php_a_za_z0_3345e31febc42a07"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3345e31febc42a07)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3345e31febc42a07)]
    fn reference_3345e31febc42a07(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3345e31febc42a07"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5ebefa3f70f86bcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5EBEFA3F70F86BCB,
        GROUP_NAME,
        "count_rust_n_s_t_namespace_5ebefa3f70f86bcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5ebefa3f70f86bcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5ebefa3f70f86bcb)]
    fn rust_5ebefa3f70f86bcb(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5ebefa3f70f86bcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5ebefa3f70f86bcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5EBEFA3F70F86BCB,
        GROUP_NAME,
        "count_rust_n_s_t_namespace_5ebefa3f70f86bcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5ebefa3f70f86bcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5ebefa3f70f86bcb)]
    fn reference_5ebefa3f70f86bcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5ebefa3f70f86bcb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d0ec3abb1ca9a191(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D0EC3ABB1CA9A191,
        GROUP_NAME,
        "count_rust_n_s_t_namespace_d0ec3abb1ca9a191"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d0ec3abb1ca9a191)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d0ec3abb1ca9a191)]
    fn rust_d0ec3abb1ca9a191(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d0ec3abb1ca9a191"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d0ec3abb1ca9a191(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D0EC3ABB1CA9A191,
        GROUP_NAME,
        "count_rust_n_s_t_namespace_d0ec3abb1ca9a191"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d0ec3abb1ca9a191)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d0ec3abb1ca9a191)]
    fn reference_d0ec3abb1ca9a191(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d0ec3abb1ca9a191"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_61140e61c5b9a3f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_61140E61C5B9A3F3,
        GROUP_NAME,
        "count_rust_url_s_s_61140e61c5b9a3f3"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_61140e61c5b9a3f3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_61140e61c5b9a3f3)]
    fn rust_61140e61c5b9a3f3(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_61140e61c5b9a3f3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_61140e61c5b9a3f3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_61140E61C5B9A3F3,
        GROUP_NAME,
        "count_rust_url_s_s_61140e61c5b9a3f3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_61140e61c5b9a3f3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_61140e61c5b9a3f3)]
    fn reference_61140e61c5b9a3f3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_61140e61c5b9a3f3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_228b3b94f9650008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_228B3B94F9650008,
        GROUP_NAME,
        "count_rust_test_file_s_s_228b3b94f9650008"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::space_run(args = (8usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::alternating(args = (10usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_228b3b94f9650008)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_228b3b94f9650008)]
    fn rust_228b3b94f9650008(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_228b3b94f9650008"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_228b3b94f9650008(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_228B3B94F9650008,
        GROUP_NAME,
        "count_rust_test_file_s_s_228b3b94f9650008"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_228b3b94f9650008)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_228b3b94f9650008)]
    fn reference_228b3b94f9650008(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_228b3b94f9650008"
        );
        std::hint::black_box(result)
    }
    fn setup_native_1f8635a17c600076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_1F8635A17C600076, GROUP_NAME, "count_pcre_s_s_1f8635a17c600076")]
    #[bench::empty(args = (0usize), setup = setup_native_1f8635a17c600076)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_1f8635a17c600076)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_1f8635a17c600076)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_1f8635a17c600076)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_1f8635a17c600076)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_1f8635a17c600076)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_1f8635a17c600076)]
    #[bench::zero_run(args = (7usize), setup = setup_native_1f8635a17c600076)]
    #[bench::space_run(args = (8usize), setup = setup_native_1f8635a17c600076)]
    #[bench::newline_run(args = (9usize), setup = setup_native_1f8635a17c600076)]
    #[bench::alternating(args = (10usize), setup = setup_native_1f8635a17c600076)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_1f8635a17c600076)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_1f8635a17c600076)]
    fn native_1f8635a17c600076(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_1f8635a17c600076"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1f8635a17c600076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_1F8635A17C600076, GROUP_NAME, "count_rust_s_s_1f8635a17c600076")]
    #[bench::empty(args = (0usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1f8635a17c600076)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1f8635a17c600076)]
    fn rust_1f8635a17c600076(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1f8635a17c600076"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1f8635a17c600076(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1F8635A17C600076,
        GROUP_NAME,
        "count_rust_s_s_1f8635a17c600076"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1f8635a17c600076)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1f8635a17c600076)]
    fn reference_1f8635a17c600076(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1f8635a17c600076"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7eadabaa4ebb99a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7EADABAA4EBB99A7,
        GROUP_NAME,
        "count_pcre_s_d_s_7eadabaa4ebb99a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::space_run(args = (8usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::alternating(args = (10usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7eadabaa4ebb99a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7eadabaa4ebb99a7)]
    fn native_7eadabaa4ebb99a7(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7eadabaa4ebb99a7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7eadabaa4ebb99a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_7EADABAA4EBB99A7, GROUP_NAME, "count_rust_s_d_s_7eadabaa4ebb99a7")]
    #[bench::empty(args = (0usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7eadabaa4ebb99a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7eadabaa4ebb99a7)]
    fn rust_7eadabaa4ebb99a7(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7eadabaa4ebb99a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7eadabaa4ebb99a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7EADABAA4EBB99A7,
        GROUP_NAME,
        "count_rust_s_d_s_7eadabaa4ebb99a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7eadabaa4ebb99a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7eadabaa4ebb99a7)]
    fn reference_7eadabaa4ebb99a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7eadabaa4ebb99a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_a377f2d62bfd031c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_A377F2D62BFD031C,
        GROUP_NAME,
        "count_pcre_ntype_s_w_s_a377f2d62bfd031c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::space_run(args = (8usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::alternating(args = (10usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_a377f2d62bfd031c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_a377f2d62bfd031c)]
    fn native_a377f2d62bfd031c(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_a377f2d62bfd031c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a377f2d62bfd031c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A377F2D62BFD031C,
        GROUP_NAME,
        "count_rust_ntype_s_w_s_a377f2d62bfd031c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a377f2d62bfd031c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a377f2d62bfd031c)]
    fn rust_a377f2d62bfd031c(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a377f2d62bfd031c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a377f2d62bfd031c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A377F2D62BFD031C,
        GROUP_NAME,
        "count_rust_ntype_s_w_s_a377f2d62bfd031c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a377f2d62bfd031c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a377f2d62bfd031c)]
    fn reference_a377f2d62bfd031c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a377f2d62bfd031c"
        );
        std::hint::black_box(result)
    }
    fn setup_native_dc0c9e805b5b4347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_DC0C9E805B5B4347,
        GROUP_NAME,
        "count_pcre_nuuid_s_w_s_dc0c9e805b5b4347"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::zero_run(args = (7usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::space_run(args = (8usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::newline_run(args = (9usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::alternating(args = (10usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_dc0c9e805b5b4347)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_dc0c9e805b5b4347)]
    fn native_dc0c9e805b5b4347(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_dc0c9e805b5b4347"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_dc0c9e805b5b4347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_DC0C9E805B5B4347,
        GROUP_NAME,
        "count_rust_nuuid_s_w_s_dc0c9e805b5b4347"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::space_run(args = (8usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::alternating(args = (10usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_dc0c9e805b5b4347)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_dc0c9e805b5b4347)]
    fn rust_dc0c9e805b5b4347(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_dc0c9e805b5b4347"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_dc0c9e805b5b4347(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_DC0C9E805B5B4347,
        GROUP_NAME,
        "count_rust_nuuid_s_w_s_dc0c9e805b5b4347"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_dc0c9e805b5b4347)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_dc0c9e805b5b4347)]
    fn reference_dc0c9e805b5b4347(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_dc0c9e805b5b4347"
        );
        std::hint::black_box(result)
    }
    fn setup_native_94069238222f4798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_94069238222F4798,
        GROUP_NAME,
        "count_pcre_mysql_version_eq_s_94069238222f4798"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_94069238222f4798)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_94069238222f4798)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_94069238222f4798)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_94069238222f4798)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_94069238222f4798)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_94069238222f4798)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_94069238222f4798)]
    #[bench::zero_run(args = (7usize), setup = setup_native_94069238222f4798)]
    #[bench::space_run(args = (8usize), setup = setup_native_94069238222f4798)]
    #[bench::newline_run(args = (9usize), setup = setup_native_94069238222f4798)]
    #[bench::alternating(args = (10usize), setup = setup_native_94069238222f4798)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_94069238222f4798)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_94069238222f4798)]
    fn native_94069238222f4798(input: support::Input) -> usize {
        let result = native_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_94069238222f4798"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_94069238222f4798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_94069238222F4798,
        GROUP_NAME,
        "count_rust_mysql_version_eq_s_94069238222f4798"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_94069238222f4798)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_94069238222f4798)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_94069238222f4798)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_94069238222f4798)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_94069238222f4798)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_94069238222f4798)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_94069238222f4798)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_94069238222f4798)]
    #[bench::space_run(args = (8usize), setup = setup_rust_94069238222f4798)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_94069238222f4798)]
    #[bench::alternating(args = (10usize), setup = setup_rust_94069238222f4798)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_94069238222f4798)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_94069238222f4798)]
    fn rust_94069238222f4798(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_94069238222f4798"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_94069238222f4798(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_94069238222F4798,
        GROUP_NAME,
        "count_rust_mysql_version_eq_s_94069238222f4798"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_94069238222f4798)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_94069238222f4798)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_94069238222f4798)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_94069238222f4798)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_94069238222f4798)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_94069238222f4798)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_94069238222f4798)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_94069238222f4798)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_94069238222f4798)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_94069238222f4798)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_94069238222f4798)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_94069238222f4798)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_94069238222f4798)]
    fn reference_94069238222f4798(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_94069238222f4798"
        );
        std::hint::black_box(result)
    }
    fn setup_native_fc3fd94b12a7a739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FC3FD94B12A7A739,
        GROUP_NAME,
        "count_pcre_s_d_s_s_fc3fd94b12a7a739"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::zero_run(args = (7usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::space_run(args = (8usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::newline_run(args = (9usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::alternating(args = (10usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_fc3fd94b12a7a739)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_fc3fd94b12a7a739)]
    fn native_fc3fd94b12a7a739(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_fc3fd94b12a7a739"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fc3fd94b12a7a739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FC3FD94B12A7A739,
        GROUP_NAME,
        "count_rust_s_d_s_s_fc3fd94b12a7a739"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fc3fd94b12a7a739)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fc3fd94b12a7a739)]
    fn rust_fc3fd94b12a7a739(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fc3fd94b12a7a739"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fc3fd94b12a7a739(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FC3FD94B12A7A739,
        GROUP_NAME,
        "count_rust_s_d_s_s_fc3fd94b12a7a739"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fc3fd94b12a7a739)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fc3fd94b12a7a739)]
    fn reference_fc3fd94b12a7a739(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fc3fd94b12a7a739"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7b6cd835ddaa9d09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7B6CD835DDAA9D09,
        GROUP_NAME,
        "count_pcre_style_width_s_d_7b6cd835ddaa9d09"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::space_run(args = (8usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::alternating(args = (10usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7b6cd835ddaa9d09)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7b6cd835ddaa9d09)]
    fn native_7b6cd835ddaa9d09(input: support::Input) -> usize {
        let result = native_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7b6cd835ddaa9d09"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7b6cd835ddaa9d09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7B6CD835DDAA9D09,
        GROUP_NAME,
        "count_rust_style_width_s_d_7b6cd835ddaa9d09"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7b6cd835ddaa9d09)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7b6cd835ddaa9d09)]
    fn rust_7b6cd835ddaa9d09(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7b6cd835ddaa9d09"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7b6cd835ddaa9d09(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7B6CD835DDAA9D09,
        GROUP_NAME,
        "count_rust_style_width_s_d_7b6cd835ddaa9d09"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7b6cd835ddaa9d09)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7b6cd835ddaa9d09)]
    fn reference_7b6cd835ddaa9d09(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7b6cd835ddaa9d09"
        );
        std::hint::black_box(result)
    }
    fn setup_native_428414b0b7f1dd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(NATIVE_428414B0B7F1DD27, GROUP_NAME, "count_pcre_s_s_428414b0b7f1dd27")]
    #[bench::empty(args = (0usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::zero_run(args = (7usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::space_run(args = (8usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::newline_run(args = (9usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::alternating(args = (10usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_428414b0b7f1dd27)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_428414b0b7f1dd27)]
    fn native_428414b0b7f1dd27(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_428414b0b7f1dd27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_428414b0b7f1dd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_428414B0B7F1DD27, GROUP_NAME, "count_rust_s_s_428414b0b7f1dd27")]
    #[bench::empty(args = (0usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::space_run(args = (8usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::alternating(args = (10usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_428414b0b7f1dd27)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_428414b0b7f1dd27)]
    fn rust_428414b0b7f1dd27(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_428414b0b7f1dd27"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_428414b0b7f1dd27(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_428414B0B7F1DD27,
        GROUP_NAME,
        "count_rust_s_s_428414b0b7f1dd27"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_428414b0b7f1dd27)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_428414b0b7f1dd27)]
    fn reference_428414b0b7f1dd27(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_428414b0b7f1dd27"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4b83f7401f6218e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4B83F7401F6218E9,
        GROUP_NAME,
        "count_rust_file_s_n_a_4b83f7401f6218e9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4b83f7401f6218e9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4b83f7401f6218e9)]
    fn rust_4b83f7401f6218e9(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4b83f7401f6218e9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4b83f7401f6218e9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4B83F7401F6218E9,
        GROUP_NAME,
        "count_rust_file_s_n_a_4b83f7401f6218e9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4b83f7401f6218e9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4b83f7401f6218e9)]
    fn reference_4b83f7401f6218e9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4b83f7401f6218e9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4ab24a1378cabe9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4AB24A1378CABE9D,
        GROUP_NAME,
        "count_rust_description_s_4ab24a1378cabe9d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4ab24a1378cabe9d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4ab24a1378cabe9d)]
    fn rust_4ab24a1378cabe9d(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4ab24a1378cabe9d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4ab24a1378cabe9d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4AB24A1378CABE9D,
        GROUP_NAME,
        "count_rust_description_s_4ab24a1378cabe9d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4ab24a1378cabe9d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4ab24a1378cabe9d)]
    fn reference_4ab24a1378cabe9d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4ab24a1378cabe9d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_387d30b50e3726a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_387D30B50E3726A7,
        GROUP_NAME,
        "count_rust_http_www_prestashop_com_387d30b50e3726a7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_387d30b50e3726a7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_387d30b50e3726a7)]
    fn rust_387d30b50e3726a7(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_387d30b50e3726a7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_387d30b50e3726a7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_387D30B50E3726A7,
        GROUP_NAME,
        "count_rust_http_www_prestashop_com_387d30b50e3726a7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_387d30b50e3726a7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_387d30b50e3726a7)]
    fn reference_387d30b50e3726a7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_387d30b50e3726a7"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5877030d3863fc37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5877030D3863FC37,
        GROUP_NAME,
        "count_pcre_ms_w_5877030d3863fc37"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5877030d3863fc37)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5877030d3863fc37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5877030d3863fc37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5877030d3863fc37)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5877030d3863fc37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5877030d3863fc37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5877030d3863fc37)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5877030d3863fc37)]
    #[bench::space_run(args = (8usize), setup = setup_native_5877030d3863fc37)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5877030d3863fc37)]
    #[bench::alternating(args = (10usize), setup = setup_native_5877030d3863fc37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5877030d3863fc37)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5877030d3863fc37)]
    fn native_5877030d3863fc37(input: support::Input) -> usize {
        let result = native_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5877030d3863fc37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5877030d3863fc37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_5877030D3863FC37, GROUP_NAME, "count_rust_ms_w_5877030d3863fc37")]
    #[bench::empty(args = (0usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5877030d3863fc37)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5877030d3863fc37)]
    fn rust_5877030d3863fc37(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5877030d3863fc37"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5877030d3863fc37(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5877030D3863FC37,
        GROUP_NAME,
        "count_rust_ms_w_5877030d3863fc37"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5877030d3863fc37)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5877030d3863fc37)]
    fn reference_5877030d3863fc37(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5877030d3863fc37"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6de18f1de873bc87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6DE18F1DE873BC87,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1452_a_6de18f1de873bc87"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6de18f1de873bc87)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6de18f1de873bc87)]
    fn rust_6de18f1de873bc87(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6de18f1de873bc87"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6de18f1de873bc87(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6DE18F1DE873BC87,
        GROUP_NAME,
        "count_rust_sqlstate_23000_1452_a_6de18f1de873bc87"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6de18f1de873bc87)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6de18f1de873bc87)]
    fn reference_6de18f1de873bc87(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6de18f1de873bc87"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4fd88e7d4c8f4922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4FD88E7D4C8F4922,
        GROUP_NAME,
        "count_rust_option_s_4fd88e7d4c8f4922"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4fd88e7d4c8f4922)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4fd88e7d4c8f4922)]
    fn rust_4fd88e7d4c8f4922(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4fd88e7d4c8f4922"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4fd88e7d4c8f4922(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4FD88E7D4C8F4922,
        GROUP_NAME,
        "count_rust_option_s_4fd88e7d4c8f4922"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4fd88e7d4c8f4922)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4fd88e7d4c8f4922)]
    fn reference_4fd88e7d4c8f4922(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4fd88e7d4c8f4922"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_55a84af50f44395b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_55A84AF50F44395B,
        GROUP_NAME,
        "count_rust_figcaption_s_55a84af50f44395b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_55a84af50f44395b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_55a84af50f44395b)]
    fn rust_55a84af50f44395b(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_55a84af50f44395b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_55a84af50f44395b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_55A84AF50F44395B,
        GROUP_NAME,
        "count_rust_figcaption_s_55a84af50f44395b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_55a84af50f44395b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_55a84af50f44395b)]
    fn reference_55a84af50f44395b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_55a84af50f44395b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6876e44d8511a9ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_6876E44D8511A9CE,
        GROUP_NAME,
        "count_rust_themuppets_proprietary_vendo_6876e44d8511a9ce"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6876e44d8511a9ce)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6876e44d8511a9ce)]
    fn rust_6876e44d8511a9ce(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6876e44d8511a9ce"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6876e44d8511a9ce(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6876E44D8511A9CE,
        GROUP_NAME,
        "count_rust_themuppets_proprietary_vendo_6876e44d8511a9ce"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6876e44d8511a9ce)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6876e44d8511a9ce)]
    fn reference_6876e44d8511a9ce(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6876e44d8511a9ce"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_89fcd2d19bb81c44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_89FCD2D19BB81C44,
        GROUP_NAME,
        "count_rust_muppets_muppets_89fcd2d19bb81c44"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::space_run(args = (8usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::alternating(args = (10usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_89fcd2d19bb81c44)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_89fcd2d19bb81c44)]
    fn rust_89fcd2d19bb81c44(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_89fcd2d19bb81c44"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_89fcd2d19bb81c44(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_89FCD2D19BB81C44,
        GROUP_NAME,
        "count_rust_muppets_muppets_89fcd2d19bb81c44"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_89fcd2d19bb81c44)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_89fcd2d19bb81c44)]
    fn reference_89fcd2d19bb81c44(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_89fcd2d19bb81c44"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ab92f1c99489519a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_AB92F1C99489519A,
        GROUP_NAME,
        "count_rust_fedora_linux_rawhide_dn_ab92f1c99489519a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ab92f1c99489519a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ab92f1c99489519a)]
    fn rust_ab92f1c99489519a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ab92f1c99489519a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ab92f1c99489519a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AB92F1C99489519A,
        GROUP_NAME,
        "count_rust_fedora_linux_rawhide_dn_ab92f1c99489519a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ab92f1c99489519a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ab92f1c99489519a)]
    fn reference_ab92f1c99489519a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ab92f1c99489519a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b070e2ef2cc84021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B070E2EF2CC84021,
        GROUP_NAME,
        "count_rust_s_r_n_t_b070e2ef2cc84021"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b070e2ef2cc84021)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b070e2ef2cc84021)]
    fn rust_b070e2ef2cc84021(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b070e2ef2cc84021"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b070e2ef2cc84021(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B070E2EF2CC84021,
        GROUP_NAME,
        "count_rust_s_r_n_t_b070e2ef2cc84021"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b070e2ef2cc84021)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b070e2ef2cc84021)]
    fn reference_b070e2ef2cc84021(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b070e2ef2cc84021"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff62a1f76ada88d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_FF62A1F76ADA88D9, GROUP_NAME, "count_rust_date_ff62a1f76ada88d9")]
    #[bench::empty(args = (0usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff62a1f76ada88d9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff62a1f76ada88d9)]
    fn rust_ff62a1f76ada88d9(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff62a1f76ada88d9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff62a1f76ada88d9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF62A1F76ADA88D9,
        GROUP_NAME,
        "count_rust_date_ff62a1f76ada88d9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff62a1f76ada88d9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff62a1f76ada88d9)]
    fn reference_ff62a1f76ada88d9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff62a1f76ada88d9"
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
                criterion::BenchmarkId::new(RUST_34238AEC048A3845.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34238aec048a3845(regime);
                    bencher.iter(|| rust_34238aec048a3845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34238AEC048A3845.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34238aec048a3845(regime);
                    bencher.iter(|| reference_34238aec048a3845(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_633D7A9EB8B4179F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_633d7a9eb8b4179f(regime);
                    bencher.iter(|| native_633d7a9eb8b4179f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_633D7A9EB8B4179F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_633d7a9eb8b4179f(regime);
                    bencher.iter(|| rust_633d7a9eb8b4179f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_633D7A9EB8B4179F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_633d7a9eb8b4179f(regime);
                    bencher.iter(|| reference_633d7a9eb8b4179f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_88D62EB89652940A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_88d62eb89652940a(regime);
                    bencher.iter(|| native_88d62eb89652940a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_88D62EB89652940A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_88d62eb89652940a(regime);
                    bencher.iter(|| rust_88d62eb89652940a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_88D62EB89652940A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_88d62eb89652940a(regime);
                    bencher.iter(|| reference_88d62eb89652940a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2838504D87A79A41.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2838504d87a79a41(regime);
                    bencher.iter(|| rust_2838504d87a79a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2838504D87A79A41.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2838504d87a79a41(regime);
                    bencher.iter(|| reference_2838504d87a79a41(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B045198C172E285.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b045198c172e285(regime);
                    bencher.iter(|| rust_4b045198c172e285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B045198C172E285.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b045198c172e285(regime);
                    bencher.iter(|| reference_4b045198c172e285(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E22B5255D290D8FB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e22b5255d290d8fb(regime);
                    bencher.iter(|| rust_e22b5255d290d8fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E22B5255D290D8FB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e22b5255d290d8fb(regime);
                    bencher.iter(|| reference_e22b5255d290d8fb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_62EFADFBA0DE6679.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_62efadfba0de6679(regime);
                    bencher.iter(|| rust_62efadfba0de6679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_62EFADFBA0DE6679.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_62efadfba0de6679(regime);
                    bencher.iter(|| reference_62efadfba0de6679(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3345E31FEBC42A07.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3345e31febc42a07(regime);
                    bencher.iter(|| rust_3345e31febc42a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3345E31FEBC42A07.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3345e31febc42a07(regime);
                    bencher.iter(|| reference_3345e31febc42a07(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5EBEFA3F70F86BCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5ebefa3f70f86bcb(regime);
                    bencher.iter(|| rust_5ebefa3f70f86bcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5EBEFA3F70F86BCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5ebefa3f70f86bcb(regime);
                    bencher.iter(|| reference_5ebefa3f70f86bcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D0EC3ABB1CA9A191.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d0ec3abb1ca9a191(regime);
                    bencher.iter(|| rust_d0ec3abb1ca9a191(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D0EC3ABB1CA9A191.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d0ec3abb1ca9a191(regime);
                    bencher.iter(|| reference_d0ec3abb1ca9a191(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_61140E61C5B9A3F3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_61140e61c5b9a3f3(regime);
                    bencher.iter(|| rust_61140e61c5b9a3f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_61140E61C5B9A3F3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_61140e61c5b9a3f3(regime);
                    bencher.iter(|| reference_61140e61c5b9a3f3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_228B3B94F9650008.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_228b3b94f9650008(regime);
                    bencher.iter(|| rust_228b3b94f9650008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_228B3B94F9650008.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_228b3b94f9650008(regime);
                    bencher.iter(|| reference_228b3b94f9650008(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_1F8635A17C600076.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_1f8635a17c600076(regime);
                    bencher.iter(|| native_1f8635a17c600076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1F8635A17C600076.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1f8635a17c600076(regime);
                    bencher.iter(|| rust_1f8635a17c600076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1F8635A17C600076.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1f8635a17c600076(regime);
                    bencher.iter(|| reference_1f8635a17c600076(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7EADABAA4EBB99A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7eadabaa4ebb99a7(regime);
                    bencher.iter(|| native_7eadabaa4ebb99a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7EADABAA4EBB99A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7eadabaa4ebb99a7(regime);
                    bencher.iter(|| rust_7eadabaa4ebb99a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7EADABAA4EBB99A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7eadabaa4ebb99a7(regime);
                    bencher.iter(|| reference_7eadabaa4ebb99a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_A377F2D62BFD031C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_a377f2d62bfd031c(regime);
                    bencher.iter(|| native_a377f2d62bfd031c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A377F2D62BFD031C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a377f2d62bfd031c(regime);
                    bencher.iter(|| rust_a377f2d62bfd031c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A377F2D62BFD031C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a377f2d62bfd031c(regime);
                    bencher.iter(|| reference_a377f2d62bfd031c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_DC0C9E805B5B4347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_dc0c9e805b5b4347(regime);
                    bencher.iter(|| native_dc0c9e805b5b4347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_DC0C9E805B5B4347.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_dc0c9e805b5b4347(regime);
                    bencher.iter(|| rust_dc0c9e805b5b4347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_DC0C9E805B5B4347.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_dc0c9e805b5b4347(regime);
                    bencher.iter(|| reference_dc0c9e805b5b4347(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_94069238222F4798.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_94069238222f4798(regime);
                    bencher.iter(|| native_94069238222f4798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_94069238222F4798.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_94069238222f4798(regime);
                    bencher.iter(|| rust_94069238222f4798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_94069238222F4798.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_94069238222f4798(regime);
                    bencher.iter(|| reference_94069238222f4798(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FC3FD94B12A7A739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_fc3fd94b12a7a739(regime);
                    bencher.iter(|| native_fc3fd94b12a7a739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FC3FD94B12A7A739.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fc3fd94b12a7a739(regime);
                    bencher.iter(|| rust_fc3fd94b12a7a739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FC3FD94B12A7A739.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fc3fd94b12a7a739(regime);
                    bencher.iter(|| reference_fc3fd94b12a7a739(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7B6CD835DDAA9D09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7b6cd835ddaa9d09(regime);
                    bencher.iter(|| native_7b6cd835ddaa9d09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7B6CD835DDAA9D09.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7b6cd835ddaa9d09(regime);
                    bencher.iter(|| rust_7b6cd835ddaa9d09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7B6CD835DDAA9D09.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7b6cd835ddaa9d09(regime);
                    bencher.iter(|| reference_7b6cd835ddaa9d09(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_428414B0B7F1DD27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_428414b0b7f1dd27(regime);
                    bencher.iter(|| native_428414b0b7f1dd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_428414B0B7F1DD27.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_428414b0b7f1dd27(regime);
                    bencher.iter(|| rust_428414b0b7f1dd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_428414B0B7F1DD27.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_428414b0b7f1dd27(regime);
                    bencher.iter(|| reference_428414b0b7f1dd27(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4B83F7401F6218E9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4b83f7401f6218e9(regime);
                    bencher.iter(|| rust_4b83f7401f6218e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4B83F7401F6218E9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4b83f7401f6218e9(regime);
                    bencher.iter(|| reference_4b83f7401f6218e9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4AB24A1378CABE9D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4ab24a1378cabe9d(regime);
                    bencher.iter(|| rust_4ab24a1378cabe9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4AB24A1378CABE9D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4ab24a1378cabe9d(regime);
                    bencher.iter(|| reference_4ab24a1378cabe9d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_387D30B50E3726A7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_387d30b50e3726a7(regime);
                    bencher.iter(|| rust_387d30b50e3726a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_387D30B50E3726A7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_387d30b50e3726a7(regime);
                    bencher.iter(|| reference_387d30b50e3726a7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5877030D3863FC37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5877030d3863fc37(regime);
                    bencher.iter(|| native_5877030d3863fc37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5877030D3863FC37.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5877030d3863fc37(regime);
                    bencher.iter(|| rust_5877030d3863fc37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5877030D3863FC37.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5877030d3863fc37(regime);
                    bencher.iter(|| reference_5877030d3863fc37(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6DE18F1DE873BC87.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6de18f1de873bc87(regime);
                    bencher.iter(|| rust_6de18f1de873bc87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6DE18F1DE873BC87.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6de18f1de873bc87(regime);
                    bencher.iter(|| reference_6de18f1de873bc87(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4FD88E7D4C8F4922.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4fd88e7d4c8f4922(regime);
                    bencher.iter(|| rust_4fd88e7d4c8f4922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4FD88E7D4C8F4922.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4fd88e7d4c8f4922(regime);
                    bencher.iter(|| reference_4fd88e7d4c8f4922(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_55A84AF50F44395B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_55a84af50f44395b(regime);
                    bencher.iter(|| rust_55a84af50f44395b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_55A84AF50F44395B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_55a84af50f44395b(regime);
                    bencher.iter(|| reference_55a84af50f44395b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6876E44D8511A9CE.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6876e44d8511a9ce(regime);
                    bencher.iter(|| rust_6876e44d8511a9ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6876E44D8511A9CE.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6876e44d8511a9ce(regime);
                    bencher.iter(|| reference_6876e44d8511a9ce(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_89FCD2D19BB81C44.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_89fcd2d19bb81c44(regime);
                    bencher.iter(|| rust_89fcd2d19bb81c44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_89FCD2D19BB81C44.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_89fcd2d19bb81c44(regime);
                    bencher.iter(|| reference_89fcd2d19bb81c44(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AB92F1C99489519A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ab92f1c99489519a(regime);
                    bencher.iter(|| rust_ab92f1c99489519a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AB92F1C99489519A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ab92f1c99489519a(regime);
                    bencher.iter(|| reference_ab92f1c99489519a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B070E2EF2CC84021.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b070e2ef2cc84021(regime);
                    bencher.iter(|| rust_b070e2ef2cc84021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B070E2EF2CC84021.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b070e2ef2cc84021(regime);
                    bencher.iter(|| reference_b070e2ef2cc84021(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF62A1F76ADA88D9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff62a1f76ada88d9(regime);
                    bencher.iter(|| rust_ff62a1f76ada88d9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF62A1F76ADA88D9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff62a1f76ada88d9(regime);
                    bencher.iter(|| reference_ff62a1f76ada88d9(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_34238AEC048A3845 , REFERENCE_34238AEC048A3845 , NATIVE_633D7A9EB8B4179F , RUST_633D7A9EB8B4179F , REFERENCE_633D7A9EB8B4179F , NATIVE_88D62EB89652940A , RUST_88D62EB89652940A , REFERENCE_88D62EB89652940A , RUST_2838504D87A79A41 , REFERENCE_2838504D87A79A41 , RUST_4B045198C172E285 , REFERENCE_4B045198C172E285 , RUST_E22B5255D290D8FB , REFERENCE_E22B5255D290D8FB , RUST_62EFADFBA0DE6679 , REFERENCE_62EFADFBA0DE6679 , RUST_3345E31FEBC42A07 , REFERENCE_3345E31FEBC42A07 , RUST_5EBEFA3F70F86BCB , REFERENCE_5EBEFA3F70F86BCB , RUST_D0EC3ABB1CA9A191 , REFERENCE_D0EC3ABB1CA9A191 , RUST_61140E61C5B9A3F3 , REFERENCE_61140E61C5B9A3F3 , RUST_228B3B94F9650008 , REFERENCE_228B3B94F9650008 , NATIVE_1F8635A17C600076 , RUST_1F8635A17C600076 , REFERENCE_1F8635A17C600076 , NATIVE_7EADABAA4EBB99A7 , RUST_7EADABAA4EBB99A7 , REFERENCE_7EADABAA4EBB99A7 , NATIVE_A377F2D62BFD031C , RUST_A377F2D62BFD031C , REFERENCE_A377F2D62BFD031C , NATIVE_DC0C9E805B5B4347 , RUST_DC0C9E805B5B4347 , REFERENCE_DC0C9E805B5B4347 , NATIVE_94069238222F4798 , RUST_94069238222F4798 , REFERENCE_94069238222F4798 , NATIVE_FC3FD94B12A7A739 , RUST_FC3FD94B12A7A739 , REFERENCE_FC3FD94B12A7A739 , NATIVE_7B6CD835DDAA9D09 , RUST_7B6CD835DDAA9D09 , REFERENCE_7B6CD835DDAA9D09 , NATIVE_428414B0B7F1DD27 , RUST_428414B0B7F1DD27 , REFERENCE_428414B0B7F1DD27 , RUST_4B83F7401F6218E9 , REFERENCE_4B83F7401F6218E9 , RUST_4AB24A1378CABE9D , REFERENCE_4AB24A1378CABE9D , RUST_387D30B50E3726A7 , REFERENCE_387D30B50E3726A7 , NATIVE_5877030D3863FC37 , RUST_5877030D3863FC37 , REFERENCE_5877030D3863FC37 , RUST_6DE18F1DE873BC87 , REFERENCE_6DE18F1DE873BC87 , RUST_4FD88E7D4C8F4922 , REFERENCE_4FD88E7D4C8F4922 , RUST_55A84AF50F44395B , REFERENCE_55A84AF50F44395B , RUST_6876E44D8511A9CE , REFERENCE_6876E44D8511A9CE , RUST_89FCD2D19BB81C44 , REFERENCE_89FCD2D19BB81C44 , RUST_AB92F1C99489519A , REFERENCE_AB92F1C99489519A , RUST_B070E2EF2CC84021 , REFERENCE_B070E2EF2CC84021 , RUST_FF62A1F76ADA88D9 , REFERENCE_FF62A1F76ADA88D9] , } , } ,);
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
