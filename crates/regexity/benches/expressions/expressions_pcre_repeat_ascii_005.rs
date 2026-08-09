//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_ascii_005";
regexity::regex!(
    Native0,
    "/authors/id/[A-Z]/[A-Z]{2}/([A-Z][A-Z0-9-]+)/",
    dialect = Pcre
);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(
    Rust0,
    "/authors/id/[A-Z]/[A-Z]{2}/([A-Z][A-Z0-9-]+)/",
    dialect = Rust
);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "look[for]what?", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "look[for]what?", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "0x([0-9A-F][0-9A-F])+", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "0x([0-9A-F][0-9A-F])+", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(
    Native3,
    "ROLE_MOD_[A-Z]+_(?P<classname>[A-Z][A-Z0-9]*)_[A-Z]+",
    dialect = Pcre
);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(
    Rust3,
    "ROLE_MOD_[A-Z]+_(?P<classname>[A-Z][A-Z0-9]*)_[A-Z]+",
    dialect = Rust
);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(
    Native4,
    "ROLE_MOD_[A-Z]+_(?P<classname>[A-Z]+)_(?P<auth>[A-Z]+)",
    dialect = Pcre
);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(
    Rust4,
    "ROLE_MOD_[A-Z]+_(?P<classname>[A-Z]+)_(?P<auth>[A-Z]+)",
    dialect = Rust
);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "CREATE[[:space:]]+TABLE", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "CREATE[[:space:]]+TABLE", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<\\?php \\$[a-z]+ = '", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<\\?php \\$[a-z]+ = '", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "enableCrashReporting[\"', ]+true", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "enableCrashReporting[\"', ]+true", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "\\\\BT[0-9.]+\\\\ButterFlyDLL\\\\", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "\\\\BT[0-9.]+\\\\ButterFlyDLL\\\\", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "<!--[a-zA-Z0-9]+>", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "<!--[a-zA-Z0-9]+>", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(
    Native10,
    "if \\(!function_exists\\('[a-z]+'\\)\\)",
    dialect = Pcre
);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(
    Rust10,
    "if \\(!function_exists\\('[a-z]+'\\)\\)",
    dialect = Rust
);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(
    Native11,
    "\\$[a-z]+=explode\\(chr\\(\\([0-9]+[-+][0-9]+\\)\\)",
    dialect = Pcre
);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(
    Rust11,
    "\\$[a-z]+=explode\\(chr\\(\\([0-9]+[-+][0-9]+\\)\\)",
    dialect = Rust
);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\$[a-z]+=\\([0-9]+[-+][0-9]+\\)", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\$[a-z]+=\\([0-9]+[-+][0-9]+\\)", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    " %d %s %4d %02d:%02d:%02d +0000\"",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(Rust13, " %d %s %4d %02d:%02d:%02d +0000\"", dialect = Rust);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "%s\\\\[a-zA-Z0-9]{12}", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "%s\\\\[a-zA-Z0-9]{12}", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "%u[A-Fa-f0-9]{4}", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "%u[A-Fa-f0-9]{4}", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "pipe\\\\[A-F0-9]{32}", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "pipe\\\\[A-F0-9]{32}", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "%[0-9A-Fa-f]{2}", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "%[0-9A-Fa-f]{2}", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(Native18, "%[a-f0-9]{2}", dialect = Pcre);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(Rust18, "%[a-f0-9]{2}", dialect = Rust);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(
    Native19,
    "Microsoft\\\\Windows\\\\Tmpe[a-z0-9]{2,8}",
    dialect = Pcre
);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(
    Rust19,
    "Microsoft\\\\Windows\\\\Tmpe[a-z0-9]{2,8}",
    dialect = Rust
);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "\\\\[0-9a-fA-F]{2}", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "\\\\[0-9a-fA-F]{2}", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "MASTER_[A-F0-9]{32}", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "MASTER_[A-F0-9]{32}", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(Native22, "DC_MUTEX-[0-9A-Z]{7}", dialect = Pcre);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(Rust22, "DC_MUTEX-[0-9A-Z]{7}", dialect = Rust);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\.[0-9]{1,3}", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\.[0-9]{1,3}", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "%[a-fA-F0-9]{2}", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "%[a-fA-F0-9]{2}", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "0x[0-9a-fA-F]{2}", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "0x[0-9a-fA-F]{2}", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "\\\\u[0-9A-F]{4}", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "\\\\u[0-9A-F]{4}", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "id=[A-F0-9]{32}", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "id=[A-F0-9]{32}", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "\\/ecp\\/[0-9a-zA-Z]{1,3}\\.js", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "\\/ecp\\/[0-9a-zA-Z]{1,3}\\.js", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "-cs [a-zA-Z0-9-{}]{3,32} -cs ", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "-cs [a-zA-Z0-9-{}]{3,32} -cs ", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "Path=\\\\\\\\[0-9a-zA-Z\\.-]{1,20}\\\\",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "Path=\\\\\\\\[0-9a-zA-Z\\.-]{1,20}\\\\",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "net localgroup administrators [a-zA-Z0-9]{1,16} \\/add",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "net localgroup administrators [a-zA-Z0-9]{1,16} \\/add",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 3625usize,
        id: "11bea926440fa533",
        pattern: "/authors/id/[A-Z]/[A-Z]{2}/([A-Z][A-Z0-9-]+)/",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 13532usize,
        id: "0d1e6d0185146a28",
        pattern: "look[for]what?",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/utils/inreplace.rb",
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
        index: 3687usize,
        id: "fa0bfbcf2e3bbc0f",
        pattern: "0x([0-9A-F][0-9A-F])+",
        engine: "W3C XML Schema regex",
        url: "https://github.com/ietf-wg-cellar/ebml-specification/blob/a4b3c4a88fe56ab4066e26f76691ca0c7c9274d7/EBMLSchema.xsd",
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
        index: 5106usize,
        id: "b7ba6bb359cdea2e",
        pattern: "ROLE_MOD_[A-Z]+_(?P<classname>[A-Z][A-Z0-9]*)_[A-Z]+",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Profile.php",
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
        index: 5105usize,
        id: "5c17195ea00835df",
        pattern: "ROLE_MOD_[A-Z]+_(?P<classname>[A-Z]+)_(?P<auth>[A-Z]+)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/Access.php",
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
        index: 4751usize,
        id: "17ff29d9f2b66b22",
        pattern: "CREATE[[:space:]]+TABLE",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/Display/Results.php",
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
        index: 4334usize,
        id: "2eaead13e42b7abb",
        pattern: "<\\?php \\$[a-z]+ = '",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_PHP_Anuna.yar",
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
        index: 13231usize,
        id: "34ef951c325b0179",
        pattern: "enableCrashReporting[\"', ]+true",
        engine: "PHP PCRE2",
        url: "https://github.com/matomo-org/matomo/blob/0dc026007b69a7da2294e3f8ae51270937ec9206/plugins/SitesManager/SiteContentDetection/RaygunCrashReporting.php",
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
        index: 7508usize,
        id: "38c0e7fdc8c38665",
        pattern: "\\\\BT[0-9.]+\\\\ButterFlyDLL\\\\",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_LURK0.yar",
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
        index: 4213usize,
        id: "47ddeea39dcf7289",
        pattern: "<!--[a-zA-Z0-9]+>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_washtml.php",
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
        index: 13457usize,
        id: "efb3fe0ac8a43b49",
        pattern: "if \\(!function_exists\\('[a-z]+'\\)\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_PHP_Anuna.yar",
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
        index: 6285usize,
        id: "208e79634f783395",
        pattern: "\\$[a-z]+=explode\\(chr\\(\\([0-9]+[-+][0-9]+\\)\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_PHP_Anuna.yar",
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
        index: 6284usize,
        id: "d481ec609b0570c6",
        pattern: "\\$[a-z]+=\\([0-9]+[-+][0-9]+\\)",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/webshells/WShell_PHP_Anuna.yar",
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
        index: 91usize,
        id: "bbbd756ba250fadb",
        pattern: " %d %s %4d %02d:%02d:%02d +0000\"",
        engine: "Perl Regexp",
        url: "https://github.com/git/git/blob/f78ce2f7b6df702f93d40b85d6bda92a3f65da79/gitweb/gitweb.perl",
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
        index: 415usize,
        id: "0c970843f7fbe2f2",
        pattern: "%s\\\\[a-zA-Z0-9]{12}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/TOOLKIT_Powerstager.yar",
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
        index: 417usize,
        id: "4701cba59a2f7c99",
        pattern: "%u[A-Fa-f0-9]{4}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/cve_rules/CVE-2010-1297.yar",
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
        index: 13643usize,
        id: "589276c68107c908",
        pattern: "pipe\\\\[A-F0-9]{32}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_Miscelanea.yar",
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
        index: 394usize,
        id: "5aae5b691ac8b47c",
        pattern: "%[0-9A-Fa-f]{2}",
        engine: "Ruby Onigmo",
        url: "https://github.com/Homebrew/brew/blob/129222b69eba9db6099742c4d1fd3ff49866b452/Library/Homebrew/vulns/identify.rb",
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
        index: 399usize,
        id: "5da30b9614d969c6",
        pattern: "%[a-f0-9]{2}",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 4980usize,
        id: "687bef444b7841f6",
        pattern: "Microsoft\\\\Windows\\\\Tmpe[a-z0-9]{2,8}",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_ism_rat.yar",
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
        index: 7513usize,
        id: "7760530d2677356d",
        pattern: "\\\\[0-9a-fA-F]{2}",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/rcube_utils.php",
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
        index: 4948usize,
        id: "7c9f83609ad25001",
        pattern: "MASTER_[A-F0-9]{32}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_Miscelanea.yar",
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
        index: 4793usize,
        id: "98610ebd41c5e6e6",
        pattern: "DC_MUTEX-[0-9A-Z]{7}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/RAT_DarkComet.yar",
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
        index: 6673usize,
        id: "a34c7f981593fcb7",
        pattern: "\\.[0-9]{1,3}",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/version/regex.pm",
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
        index: 400usize,
        id: "c539ae66dc637b5c",
        pattern: "%[a-fA-F0-9]{2}",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/App-cpanminus/fatlib/URI.pm",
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
        index: 3691usize,
        id: "cf16de5eab3ff17d",
        pattern: "0x[0-9a-fA-F]{2}",
        engine: "W3C XML Schema regex",
        url: "https://github.com/QuantumLeaps/qm/blob/21496ed205c1b1db5bb936a091f435110c156efc/qm7.xsd",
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
        index: 7545usize,
        id: "d1b077758a941310",
        pattern: "\\\\u[0-9A-F]{4}",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/class-json.php",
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
        index: 13454usize,
        id: "e51f3f8b02adccf2",
        pattern: "id=[A-F0-9]{32}",
        engine: "YARA regex",
        url: "https://github.com/Yara-Rules/rules/blob/0f93570194a80d2f2032869055808b0ddcdfb360/malware/MALW_Miscelanea.yar",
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
        index: 6884usize,
        id: "1609f336ea23fdbc",
        pattern: "\\/ecp\\/[0-9a-zA-Z]{1,3}\\.js",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/apt_hafnium_log_sigs.yar",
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
        index: 3391usize,
        id: "194aabbd9bf8e84a",
        pattern: "-cs [a-zA-Z0-9-{}]{3,32} -cs ",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/expl_commvault_cve_2025_57791.yar",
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
        index: 5075usize,
        id: "23155c671a7160e1",
        pattern: "Path=\\\\\\\\[0-9a-zA-Z\\.-]{1,20}\\\\",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/exploit_cve_2023_38146.yar",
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
        index: 13576usize,
        id: "2d3523fdf25cc4f6",
        pattern: "net localgroup administrators [a-zA-Z0-9]{1,16} \\/add",
        engine: "YARA regex",
        url: "https://github.com/Neo23x0/signature-base/blob/e737ebd96c27a52ee99485d4d3e02e9c256d1d3a/yara/gen_suspicious_strings.yar",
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
    fn setup_rust_11bea926440fa533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_11BEA926440FA533,
        GROUP_NAME,
        "count_rust_authors_id_a_z_11bea926440fa533"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_11bea926440fa533)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_11bea926440fa533)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_11bea926440fa533)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_11bea926440fa533)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_11bea926440fa533)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_11bea926440fa533)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_11bea926440fa533)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_11bea926440fa533)]
    #[bench::space_run(args = (8usize), setup = setup_rust_11bea926440fa533)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_11bea926440fa533)]
    #[bench::alternating(args = (10usize), setup = setup_rust_11bea926440fa533)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_11bea926440fa533)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_11bea926440fa533)]
    fn rust_11bea926440fa533(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_11bea926440fa533"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_11bea926440fa533(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_11BEA926440FA533,
        GROUP_NAME,
        "count_rust_authors_id_a_z_11bea926440fa533"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_11bea926440fa533)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_11bea926440fa533)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_11bea926440fa533)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_11bea926440fa533)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_11bea926440fa533)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_11bea926440fa533)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_11bea926440fa533)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_11bea926440fa533)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_11bea926440fa533)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_11bea926440fa533)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_11bea926440fa533)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_11bea926440fa533)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_11bea926440fa533)]
    fn reference_11bea926440fa533(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_11bea926440fa533"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0d1e6d0185146a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0D1E6D0185146A28,
        GROUP_NAME,
        "count_rust_look_for_what_0d1e6d0185146a28"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0d1e6d0185146a28)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0d1e6d0185146a28)]
    fn rust_0d1e6d0185146a28(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0d1e6d0185146a28"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0d1e6d0185146a28(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0D1E6D0185146A28,
        GROUP_NAME,
        "count_rust_look_for_what_0d1e6d0185146a28"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0d1e6d0185146a28)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0d1e6d0185146a28)]
    fn reference_0d1e6d0185146a28(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0d1e6d0185146a28"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_fa0bfbcf2e3bbc0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FA0BFBCF2E3BBC0F,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_fa0bfbcf2e3bbc0f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_fa0bfbcf2e3bbc0f)]
    fn rust_fa0bfbcf2e3bbc0f(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_fa0bfbcf2e3bbc0f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_fa0bfbcf2e3bbc0f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FA0BFBCF2E3BBC0F,
        GROUP_NAME,
        "count_rust_0x_0_9a_f_fa0bfbcf2e3bbc0f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_fa0bfbcf2e3bbc0f)]
    fn reference_fa0bfbcf2e3bbc0f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_fa0bfbcf2e3bbc0f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b7ba6bb359cdea2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B7BA6BB359CDEA2E,
        GROUP_NAME,
        "count_rust_role_mod_a_z_b7ba6bb359cdea2e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b7ba6bb359cdea2e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b7ba6bb359cdea2e)]
    fn rust_b7ba6bb359cdea2e(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b7ba6bb359cdea2e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b7ba6bb359cdea2e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B7BA6BB359CDEA2E,
        GROUP_NAME,
        "count_rust_role_mod_a_z_b7ba6bb359cdea2e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b7ba6bb359cdea2e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b7ba6bb359cdea2e)]
    fn reference_b7ba6bb359cdea2e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b7ba6bb359cdea2e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5c17195ea00835df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5C17195EA00835DF,
        GROUP_NAME,
        "count_rust_role_mod_a_z_5c17195ea00835df"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5c17195ea00835df)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5c17195ea00835df)]
    fn rust_5c17195ea00835df(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5c17195ea00835df"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5c17195ea00835df(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5C17195EA00835DF,
        GROUP_NAME,
        "count_rust_role_mod_a_z_5c17195ea00835df"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5c17195ea00835df)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5c17195ea00835df)]
    fn reference_5c17195ea00835df(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5c17195ea00835df"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_17ff29d9f2b66b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_17FF29D9F2B66B22,
        GROUP_NAME,
        "count_rust_create_space_table_17ff29d9f2b66b22"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::space_run(args = (8usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::alternating(args = (10usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_17ff29d9f2b66b22)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_17ff29d9f2b66b22)]
    fn rust_17ff29d9f2b66b22(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_17ff29d9f2b66b22"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_17ff29d9f2b66b22(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_17FF29D9F2B66B22,
        GROUP_NAME,
        "count_rust_create_space_table_17ff29d9f2b66b22"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_17ff29d9f2b66b22)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_17ff29d9f2b66b22)]
    fn reference_17ff29d9f2b66b22(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_17ff29d9f2b66b22"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2eaead13e42b7abb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2EAEAD13E42B7ABB,
        GROUP_NAME,
        "count_rust_php_a_z_2eaead13e42b7abb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2eaead13e42b7abb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2eaead13e42b7abb)]
    fn rust_2eaead13e42b7abb(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2eaead13e42b7abb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2eaead13e42b7abb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2EAEAD13E42B7ABB,
        GROUP_NAME,
        "count_rust_php_a_z_2eaead13e42b7abb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2eaead13e42b7abb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2eaead13e42b7abb)]
    fn reference_2eaead13e42b7abb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2eaead13e42b7abb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34ef951c325b0179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34EF951C325B0179,
        GROUP_NAME,
        "count_rust_enablecrashreporting_true_34ef951c325b0179"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34ef951c325b0179)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34ef951c325b0179)]
    fn rust_34ef951c325b0179(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34ef951c325b0179"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34ef951c325b0179(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34EF951C325B0179,
        GROUP_NAME,
        "count_rust_enablecrashreporting_true_34ef951c325b0179"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34ef951c325b0179)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34ef951c325b0179)]
    fn reference_34ef951c325b0179(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34ef951c325b0179"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_38c0e7fdc8c38665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_38C0E7FDC8C38665,
        GROUP_NAME,
        "count_rust_bt_0_9_butterflydll_38c0e7fdc8c38665"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::space_run(args = (8usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::alternating(args = (10usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_38c0e7fdc8c38665)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_38c0e7fdc8c38665)]
    fn rust_38c0e7fdc8c38665(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_38c0e7fdc8c38665"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_38c0e7fdc8c38665(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_38C0E7FDC8C38665,
        GROUP_NAME,
        "count_rust_bt_0_9_butterflydll_38c0e7fdc8c38665"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_38c0e7fdc8c38665)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_38c0e7fdc8c38665)]
    fn reference_38c0e7fdc8c38665(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_38c0e7fdc8c38665"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_47ddeea39dcf7289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_47DDEEA39DCF7289,
        GROUP_NAME,
        "count_rust_a_za_z0_9_47ddeea39dcf7289"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::space_run(args = (8usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::alternating(args = (10usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_47ddeea39dcf7289)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_47ddeea39dcf7289)]
    fn rust_47ddeea39dcf7289(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_47ddeea39dcf7289"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_47ddeea39dcf7289(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_47DDEEA39DCF7289,
        GROUP_NAME,
        "count_rust_a_za_z0_9_47ddeea39dcf7289"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_47ddeea39dcf7289)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_47ddeea39dcf7289)]
    fn reference_47ddeea39dcf7289(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_47ddeea39dcf7289"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_efb3fe0ac8a43b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EFB3FE0AC8A43B49,
        GROUP_NAME,
        "count_rust_if_function_exists_a_efb3fe0ac8a43b49"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::space_run(args = (8usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::alternating(args = (10usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_efb3fe0ac8a43b49)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_efb3fe0ac8a43b49)]
    fn rust_efb3fe0ac8a43b49(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_efb3fe0ac8a43b49"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_efb3fe0ac8a43b49(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EFB3FE0AC8A43B49,
        GROUP_NAME,
        "count_rust_if_function_exists_a_efb3fe0ac8a43b49"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_efb3fe0ac8a43b49)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_efb3fe0ac8a43b49)]
    fn reference_efb3fe0ac8a43b49(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_efb3fe0ac8a43b49"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_208e79634f783395(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_208E79634F783395,
        GROUP_NAME,
        "count_rust_a_z_explode_chr_208e79634f783395"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_208e79634f783395)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_208e79634f783395)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_208e79634f783395)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_208e79634f783395)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_208e79634f783395)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_208e79634f783395)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_208e79634f783395)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_208e79634f783395)]
    #[bench::space_run(args = (8usize), setup = setup_rust_208e79634f783395)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_208e79634f783395)]
    #[bench::alternating(args = (10usize), setup = setup_rust_208e79634f783395)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_208e79634f783395)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_208e79634f783395)]
    fn rust_208e79634f783395(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_208e79634f783395"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_208e79634f783395(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_208E79634F783395,
        GROUP_NAME,
        "count_rust_a_z_explode_chr_208e79634f783395"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_208e79634f783395)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_208e79634f783395)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_208e79634f783395)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_208e79634f783395)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_208e79634f783395)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_208e79634f783395)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_208e79634f783395)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_208e79634f783395)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_208e79634f783395)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_208e79634f783395)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_208e79634f783395)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_208e79634f783395)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_208e79634f783395)]
    fn reference_208e79634f783395(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_208e79634f783395"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d481ec609b0570c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D481EC609B0570C6,
        GROUP_NAME,
        "count_rust_a_z_0_9_d481ec609b0570c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d481ec609b0570c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d481ec609b0570c6)]
    fn rust_d481ec609b0570c6(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d481ec609b0570c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d481ec609b0570c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D481EC609B0570C6,
        GROUP_NAME,
        "count_rust_a_z_0_9_d481ec609b0570c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d481ec609b0570c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d481ec609b0570c6)]
    fn reference_d481ec609b0570c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d481ec609b0570c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bbbd756ba250fadb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BBBD756BA250FADB,
        GROUP_NAME,
        "count_rust_d_s_4d_02d_bbbd756ba250fadb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bbbd756ba250fadb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bbbd756ba250fadb)]
    fn rust_bbbd756ba250fadb(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bbbd756ba250fadb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bbbd756ba250fadb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BBBD756BA250FADB,
        GROUP_NAME,
        "count_rust_d_s_4d_02d_bbbd756ba250fadb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bbbd756ba250fadb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bbbd756ba250fadb)]
    fn reference_bbbd756ba250fadb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bbbd756ba250fadb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c970843f7fbe2f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C970843F7FBE2F2,
        GROUP_NAME,
        "count_rust_s_a_za_z0_0c970843f7fbe2f2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c970843f7fbe2f2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c970843f7fbe2f2)]
    fn rust_0c970843f7fbe2f2(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c970843f7fbe2f2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c970843f7fbe2f2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C970843F7FBE2F2,
        GROUP_NAME,
        "count_rust_s_a_za_z0_0c970843f7fbe2f2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c970843f7fbe2f2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c970843f7fbe2f2)]
    fn reference_0c970843f7fbe2f2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c970843f7fbe2f2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4701cba59a2f7c99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4701CBA59A2F7C99,
        GROUP_NAME,
        "count_rust_u_a_fa_f0_4701cba59a2f7c99"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4701cba59a2f7c99)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4701cba59a2f7c99)]
    fn rust_4701cba59a2f7c99(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4701cba59a2f7c99"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4701cba59a2f7c99(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4701CBA59A2F7C99,
        GROUP_NAME,
        "count_rust_u_a_fa_f0_4701cba59a2f7c99"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4701cba59a2f7c99)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4701cba59a2f7c99)]
    fn reference_4701cba59a2f7c99(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4701cba59a2f7c99"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_589276c68107c908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_589276C68107C908,
        GROUP_NAME,
        "count_rust_pipe_a_f0_9_589276c68107c908"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_589276c68107c908)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_589276c68107c908)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_589276c68107c908)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_589276c68107c908)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_589276c68107c908)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_589276c68107c908)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_589276c68107c908)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_589276c68107c908)]
    #[bench::space_run(args = (8usize), setup = setup_rust_589276c68107c908)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_589276c68107c908)]
    #[bench::alternating(args = (10usize), setup = setup_rust_589276c68107c908)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_589276c68107c908)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_589276c68107c908)]
    fn rust_589276c68107c908(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_589276c68107c908"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_589276c68107c908(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_589276C68107C908,
        GROUP_NAME,
        "count_rust_pipe_a_f0_9_589276c68107c908"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_589276c68107c908)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_589276c68107c908)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_589276c68107c908)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_589276c68107c908)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_589276c68107c908)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_589276c68107c908)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_589276c68107c908)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_589276c68107c908)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_589276c68107c908)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_589276c68107c908)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_589276c68107c908)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_589276c68107c908)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_589276c68107c908)]
    fn reference_589276c68107c908(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_589276c68107c908"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5aae5b691ac8b47c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5AAE5B691AC8B47C,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_5aae5b691ac8b47c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5aae5b691ac8b47c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5aae5b691ac8b47c)]
    fn rust_5aae5b691ac8b47c(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5aae5b691ac8b47c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5aae5b691ac8b47c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5AAE5B691AC8B47C,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_5aae5b691ac8b47c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5aae5b691ac8b47c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5aae5b691ac8b47c)]
    fn reference_5aae5b691ac8b47c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5aae5b691ac8b47c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5da30b9614d969c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5DA30B9614D969C6,
        GROUP_NAME,
        "count_rust_a_f0_9_2_5da30b9614d969c6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5da30b9614d969c6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5da30b9614d969c6)]
    fn rust_5da30b9614d969c6(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5da30b9614d969c6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5da30b9614d969c6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5DA30B9614D969C6,
        GROUP_NAME,
        "count_rust_a_f0_9_2_5da30b9614d969c6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5da30b9614d969c6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5da30b9614d969c6)]
    fn reference_5da30b9614d969c6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5da30b9614d969c6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_687bef444b7841f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_687BEF444B7841F6,
        GROUP_NAME,
        "count_rust_microsoft_windows_tmpe_a_687bef444b7841f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_687bef444b7841f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_687bef444b7841f6)]
    fn rust_687bef444b7841f6(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_687bef444b7841f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_687bef444b7841f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_687BEF444B7841F6,
        GROUP_NAME,
        "count_rust_microsoft_windows_tmpe_a_687bef444b7841f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_687bef444b7841f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_687bef444b7841f6)]
    fn reference_687bef444b7841f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_687bef444b7841f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7760530d2677356d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7760530D2677356D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_7760530d2677356d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7760530d2677356d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7760530d2677356d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7760530d2677356d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7760530d2677356d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7760530d2677356d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7760530d2677356d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7760530d2677356d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7760530d2677356d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7760530d2677356d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7760530d2677356d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7760530d2677356d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7760530d2677356d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7760530d2677356d)]
    fn rust_7760530d2677356d(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7760530d2677356d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7760530d2677356d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7760530D2677356D,
        GROUP_NAME,
        "count_rust_0_9a_fa_f_7760530d2677356d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7760530d2677356d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7760530d2677356d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7760530d2677356d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7760530d2677356d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7760530d2677356d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7760530d2677356d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7760530d2677356d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7760530d2677356d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7760530d2677356d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7760530d2677356d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7760530d2677356d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7760530d2677356d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7760530d2677356d)]
    fn reference_7760530d2677356d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7760530d2677356d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7c9f83609ad25001(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7C9F83609AD25001,
        GROUP_NAME,
        "count_rust_master_a_f0_9_7c9f83609ad25001"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7c9f83609ad25001)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7c9f83609ad25001)]
    fn rust_7c9f83609ad25001(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7c9f83609ad25001"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7c9f83609ad25001(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7C9F83609AD25001,
        GROUP_NAME,
        "count_rust_master_a_f0_9_7c9f83609ad25001"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7c9f83609ad25001)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7c9f83609ad25001)]
    fn reference_7c9f83609ad25001(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7c9f83609ad25001"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_98610ebd41c5e6e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_98610EBD41C5E6E6,
        GROUP_NAME,
        "count_rust_dc_mutex_0_9a_98610ebd41c5e6e6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_98610ebd41c5e6e6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_98610ebd41c5e6e6)]
    fn rust_98610ebd41c5e6e6(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_98610ebd41c5e6e6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_98610ebd41c5e6e6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_98610EBD41C5E6E6,
        GROUP_NAME,
        "count_rust_dc_mutex_0_9a_98610ebd41c5e6e6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_98610ebd41c5e6e6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_98610ebd41c5e6e6)]
    fn reference_98610ebd41c5e6e6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_98610ebd41c5e6e6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a34c7f981593fcb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A34C7F981593FCB7,
        GROUP_NAME,
        "count_rust_0_9_1_3_a34c7f981593fcb7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a34c7f981593fcb7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a34c7f981593fcb7)]
    fn rust_a34c7f981593fcb7(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a34c7f981593fcb7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a34c7f981593fcb7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A34C7F981593FCB7,
        GROUP_NAME,
        "count_rust_0_9_1_3_a34c7f981593fcb7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a34c7f981593fcb7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a34c7f981593fcb7)]
    fn reference_a34c7f981593fcb7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a34c7f981593fcb7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c539ae66dc637b5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C539AE66DC637B5C,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_c539ae66dc637b5c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c539ae66dc637b5c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c539ae66dc637b5c)]
    fn rust_c539ae66dc637b5c(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c539ae66dc637b5c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c539ae66dc637b5c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C539AE66DC637B5C,
        GROUP_NAME,
        "count_rust_a_fa_f0_9_c539ae66dc637b5c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c539ae66dc637b5c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c539ae66dc637b5c)]
    fn reference_c539ae66dc637b5c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c539ae66dc637b5c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cf16de5eab3ff17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CF16DE5EAB3FF17D,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_cf16de5eab3ff17d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cf16de5eab3ff17d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cf16de5eab3ff17d)]
    fn rust_cf16de5eab3ff17d(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cf16de5eab3ff17d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cf16de5eab3ff17d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CF16DE5EAB3FF17D,
        GROUP_NAME,
        "count_rust_0x_0_9a_fa_cf16de5eab3ff17d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cf16de5eab3ff17d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cf16de5eab3ff17d)]
    fn reference_cf16de5eab3ff17d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cf16de5eab3ff17d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d1b077758a941310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D1B077758A941310,
        GROUP_NAME,
        "count_rust_u_0_9a_f_d1b077758a941310"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d1b077758a941310)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d1b077758a941310)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d1b077758a941310)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d1b077758a941310)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d1b077758a941310)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d1b077758a941310)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d1b077758a941310)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d1b077758a941310)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d1b077758a941310)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d1b077758a941310)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d1b077758a941310)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d1b077758a941310)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d1b077758a941310)]
    fn rust_d1b077758a941310(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d1b077758a941310"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d1b077758a941310(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D1B077758A941310,
        GROUP_NAME,
        "count_rust_u_0_9a_f_d1b077758a941310"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d1b077758a941310)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d1b077758a941310)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d1b077758a941310)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d1b077758a941310)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d1b077758a941310)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d1b077758a941310)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d1b077758a941310)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d1b077758a941310)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d1b077758a941310)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d1b077758a941310)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d1b077758a941310)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d1b077758a941310)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d1b077758a941310)]
    fn reference_d1b077758a941310(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d1b077758a941310"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_e51f3f8b02adccf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_E51F3F8B02ADCCF2,
        GROUP_NAME,
        "count_rust_id_a_f0_9_e51f3f8b02adccf2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_e51f3f8b02adccf2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_e51f3f8b02adccf2)]
    fn rust_e51f3f8b02adccf2(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_e51f3f8b02adccf2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_e51f3f8b02adccf2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_E51F3F8B02ADCCF2,
        GROUP_NAME,
        "count_rust_id_a_f0_9_e51f3f8b02adccf2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_e51f3f8b02adccf2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_e51f3f8b02adccf2)]
    fn reference_e51f3f8b02adccf2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_e51f3f8b02adccf2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_1609f336ea23fdbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_1609F336EA23FDBC,
        GROUP_NAME,
        "count_rust_ecp_0_9a_za_1609f336ea23fdbc"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::space_run(args = (8usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::alternating(args = (10usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_1609f336ea23fdbc)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_1609f336ea23fdbc)]
    fn rust_1609f336ea23fdbc(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_1609f336ea23fdbc"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_1609f336ea23fdbc(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_1609F336EA23FDBC,
        GROUP_NAME,
        "count_rust_ecp_0_9a_za_1609f336ea23fdbc"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_1609f336ea23fdbc)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_1609f336ea23fdbc)]
    fn reference_1609f336ea23fdbc(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_1609f336ea23fdbc"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_194aabbd9bf8e84a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_194AABBD9BF8E84A,
        GROUP_NAME,
        "count_rust_cs_a_za_z0_194aabbd9bf8e84a"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::space_run(args = (8usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::alternating(args = (10usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_194aabbd9bf8e84a)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_194aabbd9bf8e84a)]
    fn rust_194aabbd9bf8e84a(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_194aabbd9bf8e84a"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_194aabbd9bf8e84a(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_194AABBD9BF8E84A,
        GROUP_NAME,
        "count_rust_cs_a_za_z0_194aabbd9bf8e84a"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_194aabbd9bf8e84a)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_194aabbd9bf8e84a)]
    fn reference_194aabbd9bf8e84a(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_194aabbd9bf8e84a"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_23155c671a7160e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_23155C671A7160E1,
        GROUP_NAME,
        "count_rust_path_0_9a_za_23155c671a7160e1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_23155c671a7160e1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_23155c671a7160e1)]
    fn rust_23155c671a7160e1(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_23155c671a7160e1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_23155c671a7160e1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_23155C671A7160E1,
        GROUP_NAME,
        "count_rust_path_0_9a_za_23155c671a7160e1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_23155c671a7160e1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_23155c671a7160e1)]
    fn reference_23155c671a7160e1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_23155c671a7160e1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_2d3523fdf25cc4f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2D3523FDF25CC4F6,
        GROUP_NAME,
        "count_rust_net_localgroup_administrator_2d3523fdf25cc4f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2d3523fdf25cc4f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2d3523fdf25cc4f6)]
    fn rust_2d3523fdf25cc4f6(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2d3523fdf25cc4f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2d3523fdf25cc4f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2D3523FDF25CC4F6,
        GROUP_NAME,
        "count_rust_net_localgroup_administrator_2d3523fdf25cc4f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2d3523fdf25cc4f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2d3523fdf25cc4f6)]
    fn reference_2d3523fdf25cc4f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2d3523fdf25cc4f6"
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
                criterion::BenchmarkId::new(RUST_11BEA926440FA533.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_11bea926440fa533(regime);
                    bencher.iter(|| rust_11bea926440fa533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_11BEA926440FA533.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_11bea926440fa533(regime);
                    bencher.iter(|| reference_11bea926440fa533(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0D1E6D0185146A28.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0d1e6d0185146a28(regime);
                    bencher.iter(|| rust_0d1e6d0185146a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0D1E6D0185146A28.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0d1e6d0185146a28(regime);
                    bencher.iter(|| reference_0d1e6d0185146a28(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FA0BFBCF2E3BBC0F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_fa0bfbcf2e3bbc0f(regime);
                    bencher.iter(|| rust_fa0bfbcf2e3bbc0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FA0BFBCF2E3BBC0F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_fa0bfbcf2e3bbc0f(regime);
                    bencher.iter(|| reference_fa0bfbcf2e3bbc0f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B7BA6BB359CDEA2E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b7ba6bb359cdea2e(regime);
                    bencher.iter(|| rust_b7ba6bb359cdea2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B7BA6BB359CDEA2E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b7ba6bb359cdea2e(regime);
                    bencher.iter(|| reference_b7ba6bb359cdea2e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5C17195EA00835DF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5c17195ea00835df(regime);
                    bencher.iter(|| rust_5c17195ea00835df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5C17195EA00835DF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5c17195ea00835df(regime);
                    bencher.iter(|| reference_5c17195ea00835df(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_17FF29D9F2B66B22.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_17ff29d9f2b66b22(regime);
                    bencher.iter(|| rust_17ff29d9f2b66b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_17FF29D9F2B66B22.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_17ff29d9f2b66b22(regime);
                    bencher.iter(|| reference_17ff29d9f2b66b22(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2EAEAD13E42B7ABB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2eaead13e42b7abb(regime);
                    bencher.iter(|| rust_2eaead13e42b7abb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2EAEAD13E42B7ABB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2eaead13e42b7abb(regime);
                    bencher.iter(|| reference_2eaead13e42b7abb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34EF951C325B0179.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34ef951c325b0179(regime);
                    bencher.iter(|| rust_34ef951c325b0179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34EF951C325B0179.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34ef951c325b0179(regime);
                    bencher.iter(|| reference_34ef951c325b0179(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_38C0E7FDC8C38665.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_38c0e7fdc8c38665(regime);
                    bencher.iter(|| rust_38c0e7fdc8c38665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_38C0E7FDC8C38665.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_38c0e7fdc8c38665(regime);
                    bencher.iter(|| reference_38c0e7fdc8c38665(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_47DDEEA39DCF7289.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_47ddeea39dcf7289(regime);
                    bencher.iter(|| rust_47ddeea39dcf7289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_47DDEEA39DCF7289.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_47ddeea39dcf7289(regime);
                    bencher.iter(|| reference_47ddeea39dcf7289(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EFB3FE0AC8A43B49.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_efb3fe0ac8a43b49(regime);
                    bencher.iter(|| rust_efb3fe0ac8a43b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EFB3FE0AC8A43B49.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_efb3fe0ac8a43b49(regime);
                    bencher.iter(|| reference_efb3fe0ac8a43b49(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_208E79634F783395.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_208e79634f783395(regime);
                    bencher.iter(|| rust_208e79634f783395(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_208E79634F783395.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_208e79634f783395(regime);
                    bencher.iter(|| reference_208e79634f783395(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D481EC609B0570C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d481ec609b0570c6(regime);
                    bencher.iter(|| rust_d481ec609b0570c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D481EC609B0570C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d481ec609b0570c6(regime);
                    bencher.iter(|| reference_d481ec609b0570c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BBBD756BA250FADB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bbbd756ba250fadb(regime);
                    bencher.iter(|| rust_bbbd756ba250fadb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BBBD756BA250FADB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bbbd756ba250fadb(regime);
                    bencher.iter(|| reference_bbbd756ba250fadb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C970843F7FBE2F2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c970843f7fbe2f2(regime);
                    bencher.iter(|| rust_0c970843f7fbe2f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C970843F7FBE2F2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c970843f7fbe2f2(regime);
                    bencher.iter(|| reference_0c970843f7fbe2f2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4701CBA59A2F7C99.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4701cba59a2f7c99(regime);
                    bencher.iter(|| rust_4701cba59a2f7c99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4701CBA59A2F7C99.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4701cba59a2f7c99(regime);
                    bencher.iter(|| reference_4701cba59a2f7c99(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_589276C68107C908.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_589276c68107c908(regime);
                    bencher.iter(|| rust_589276c68107c908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_589276C68107C908.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_589276c68107c908(regime);
                    bencher.iter(|| reference_589276c68107c908(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5AAE5B691AC8B47C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5aae5b691ac8b47c(regime);
                    bencher.iter(|| rust_5aae5b691ac8b47c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5AAE5B691AC8B47C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5aae5b691ac8b47c(regime);
                    bencher.iter(|| reference_5aae5b691ac8b47c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5DA30B9614D969C6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5da30b9614d969c6(regime);
                    bencher.iter(|| rust_5da30b9614d969c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5DA30B9614D969C6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5da30b9614d969c6(regime);
                    bencher.iter(|| reference_5da30b9614d969c6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_687BEF444B7841F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_687bef444b7841f6(regime);
                    bencher.iter(|| rust_687bef444b7841f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_687BEF444B7841F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_687bef444b7841f6(regime);
                    bencher.iter(|| reference_687bef444b7841f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7760530D2677356D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7760530d2677356d(regime);
                    bencher.iter(|| rust_7760530d2677356d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7760530D2677356D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7760530d2677356d(regime);
                    bencher.iter(|| reference_7760530d2677356d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7C9F83609AD25001.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7c9f83609ad25001(regime);
                    bencher.iter(|| rust_7c9f83609ad25001(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7C9F83609AD25001.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7c9f83609ad25001(regime);
                    bencher.iter(|| reference_7c9f83609ad25001(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_98610EBD41C5E6E6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_98610ebd41c5e6e6(regime);
                    bencher.iter(|| rust_98610ebd41c5e6e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_98610EBD41C5E6E6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_98610ebd41c5e6e6(regime);
                    bencher.iter(|| reference_98610ebd41c5e6e6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A34C7F981593FCB7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a34c7f981593fcb7(regime);
                    bencher.iter(|| rust_a34c7f981593fcb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A34C7F981593FCB7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a34c7f981593fcb7(regime);
                    bencher.iter(|| reference_a34c7f981593fcb7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C539AE66DC637B5C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c539ae66dc637b5c(regime);
                    bencher.iter(|| rust_c539ae66dc637b5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C539AE66DC637B5C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c539ae66dc637b5c(regime);
                    bencher.iter(|| reference_c539ae66dc637b5c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CF16DE5EAB3FF17D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cf16de5eab3ff17d(regime);
                    bencher.iter(|| rust_cf16de5eab3ff17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CF16DE5EAB3FF17D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cf16de5eab3ff17d(regime);
                    bencher.iter(|| reference_cf16de5eab3ff17d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D1B077758A941310.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d1b077758a941310(regime);
                    bencher.iter(|| rust_d1b077758a941310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D1B077758A941310.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d1b077758a941310(regime);
                    bencher.iter(|| reference_d1b077758a941310(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_E51F3F8B02ADCCF2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_e51f3f8b02adccf2(regime);
                    bencher.iter(|| rust_e51f3f8b02adccf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_E51F3F8B02ADCCF2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_e51f3f8b02adccf2(regime);
                    bencher.iter(|| reference_e51f3f8b02adccf2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_1609F336EA23FDBC.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_1609f336ea23fdbc(regime);
                    bencher.iter(|| rust_1609f336ea23fdbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_1609F336EA23FDBC.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_1609f336ea23fdbc(regime);
                    bencher.iter(|| reference_1609f336ea23fdbc(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_194AABBD9BF8E84A.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_194aabbd9bf8e84a(regime);
                    bencher.iter(|| rust_194aabbd9bf8e84a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_194AABBD9BF8E84A.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_194aabbd9bf8e84a(regime);
                    bencher.iter(|| reference_194aabbd9bf8e84a(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_23155C671A7160E1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_23155c671a7160e1(regime);
                    bencher.iter(|| rust_23155c671a7160e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_23155C671A7160E1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_23155c671a7160e1(regime);
                    bencher.iter(|| reference_23155c671a7160e1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_2D3523FDF25CC4F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2d3523fdf25cc4f6(regime);
                    bencher.iter(|| rust_2d3523fdf25cc4f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2D3523FDF25CC4F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2d3523fdf25cc4f6(regime);
                    bencher.iter(|| reference_2d3523fdf25cc4f6(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_11BEA926440FA533 , REFERENCE_11BEA926440FA533 , RUST_0D1E6D0185146A28 , REFERENCE_0D1E6D0185146A28 , RUST_FA0BFBCF2E3BBC0F , REFERENCE_FA0BFBCF2E3BBC0F , RUST_B7BA6BB359CDEA2E , REFERENCE_B7BA6BB359CDEA2E , RUST_5C17195EA00835DF , REFERENCE_5C17195EA00835DF , RUST_17FF29D9F2B66B22 , REFERENCE_17FF29D9F2B66B22 , RUST_2EAEAD13E42B7ABB , REFERENCE_2EAEAD13E42B7ABB , RUST_34EF951C325B0179 , REFERENCE_34EF951C325B0179 , RUST_38C0E7FDC8C38665 , REFERENCE_38C0E7FDC8C38665 , RUST_47DDEEA39DCF7289 , REFERENCE_47DDEEA39DCF7289 , RUST_EFB3FE0AC8A43B49 , REFERENCE_EFB3FE0AC8A43B49 , RUST_208E79634F783395 , REFERENCE_208E79634F783395 , RUST_D481EC609B0570C6 , REFERENCE_D481EC609B0570C6 , RUST_BBBD756BA250FADB , REFERENCE_BBBD756BA250FADB , RUST_0C970843F7FBE2F2 , REFERENCE_0C970843F7FBE2F2 , RUST_4701CBA59A2F7C99 , REFERENCE_4701CBA59A2F7C99 , RUST_589276C68107C908 , REFERENCE_589276C68107C908 , RUST_5AAE5B691AC8B47C , REFERENCE_5AAE5B691AC8B47C , RUST_5DA30B9614D969C6 , REFERENCE_5DA30B9614D969C6 , RUST_687BEF444B7841F6 , REFERENCE_687BEF444B7841F6 , RUST_7760530D2677356D , REFERENCE_7760530D2677356D , RUST_7C9F83609AD25001 , REFERENCE_7C9F83609AD25001 , RUST_98610EBD41C5E6E6 , REFERENCE_98610EBD41C5E6E6 , RUST_A34C7F981593FCB7 , REFERENCE_A34C7F981593FCB7 , RUST_C539AE66DC637B5C , REFERENCE_C539AE66DC637B5C , RUST_CF16DE5EAB3FF17D , REFERENCE_CF16DE5EAB3FF17D , RUST_D1B077758A941310 , REFERENCE_D1B077758A941310 , RUST_E51F3F8B02ADCCF2 , REFERENCE_E51F3F8B02ADCCF2 , RUST_1609F336EA23FDBC , REFERENCE_1609F336EA23FDBC , RUST_194AABBD9BF8E84A , REFERENCE_194AABBD9BF8E84A , RUST_23155C671A7160E1 , REFERENCE_23155C671A7160E1 , RUST_2D3523FDF25CC4F6 , REFERENCE_2D3523FDF25CC4F6] , } , } ,);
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
