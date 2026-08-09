//! Count workloads for related pcre expressions.

use std::sync::OnceLock;
#[path = "support.rs"]
mod support;

const GROUP_NAME: &str = "expressions_pcre_repeat_unicode_018";
regexity::regex!(Native0, "Revision: (\\S*)", dialect = Pcre);
fn native_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Native0.count(text)
}
regexity::regex!(Rust0, "Revision: (\\S*)", dialect = Rust);
fn rust_count_0(text: &str) -> usize {
    use regexity::Regex as _;
    Rust0.count(text)
}
regexity::regex!(Native1, "CREATE TABLE ([^ ]*)", dialect = Pcre);
fn native_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Native1.count(text)
}
regexity::regex!(Rust1, "CREATE TABLE ([^ ]*)", dialect = Rust);
fn rust_count_1(text: &str) -> usize {
    use regexity::Regex as _;
    Rust1.count(text)
}
regexity::regex!(Native2, "link currently points to (.*)", dialect = Pcre);
fn native_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Native2.count(text)
}
regexity::regex!(Rust2, "link currently points to (.*)", dialect = Rust);
fn rust_count_2(text: &str) -> usize {
    use regexity::Regex as _;
    Rust2.count(text)
}
regexity::regex!(Native3, "authors/id/(.*)", dialect = Pcre);
fn native_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Native3.count(text)
}
regexity::regex!(Rust3, "authors/id/(.*)", dialect = Rust);
fn rust_count_3(text: &str) -> usize {
    use regexity::Regex as _;
    Rust3.count(text)
}
regexity::regex!(Native4, "CREATE DATABASE ([^ ]*)", dialect = Pcre);
fn native_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Native4.count(text)
}
regexity::regex!(Rust4, "CREATE DATABASE ([^ ]*)", dialect = Rust);
fn rust_count_4(text: &str) -> usize {
    use regexity::Regex as _;
    Rust4.count(text)
}
regexity::regex!(Native5, "DidRemove: (.*)", dialect = Pcre);
fn native_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Native5.count(text)
}
regexity::regex!(Rust5, "DidRemove: (.*)", dialect = Rust);
fn rust_count_5(text: &str) -> usize {
    use regexity::Regex as _;
    Rust5.count(text)
}
regexity::regex!(Native6, "<p><\\/p>(.*)", dialect = Pcre);
fn native_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Native6.count(text)
}
regexity::regex!(Rust6, "<p><\\/p>(.*)", dialect = Rust);
fn rust_count_6(text: &str) -> usize {
    use regexity::Regex as _;
    Rust6.count(text)
}
regexity::regex!(Native7, "Cleavage site predictions (.*)", dialect = Pcre);
fn native_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Native7.count(text)
}
regexity::regex!(Rust7, "Cleavage site predictions (.*)", dialect = Rust);
fn rust_count_7(text: &str) -> usize {
    use regexity::Regex as _;
    Rust7.count(text)
}
regexity::regex!(Native8, "UPDATE ([^ ]*)", dialect = Pcre);
fn native_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Native8.count(text)
}
regexity::regex!(Rust8, "UPDATE ([^ ]*)", dialect = Rust);
fn rust_count_8(text: &str) -> usize {
    use regexity::Regex as _;
    Rust8.count(text)
}
regexity::regex!(Native9, "DidSet: (.*)", dialect = Pcre);
fn native_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Native9.count(text)
}
regexity::regex!(Rust9, "DidSet: (.*)", dialect = Rust);
fn rust_count_9(text: &str) -> usize {
    use regexity::Regex as _;
    Rust9.count(text)
}
regexity::regex!(Native10, "INSERT INTO ([^ ]*)", dialect = Pcre);
fn native_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Native10.count(text)
}
regexity::regex!(Rust10, "INSERT INTO ([^ ]*)", dialect = Rust);
fn rust_count_10(text: &str) -> usize {
    use regexity::Regex as _;
    Rust10.count(text)
}
regexity::regex!(Native11, "module: (.*)", dialect = Pcre);
fn native_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Native11.count(text)
}
regexity::regex!(Rust11, "module: (.*)", dialect = Rust);
fn rust_count_11(text: &str) -> usize {
    use regexity::Regex as _;
    Rust11.count(text)
}
regexity::regex!(Native12, "\\|([^[:alnum:]]*)[\\n[:space:]]", dialect = Pcre);
fn native_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Native12.count(text)
}
regexity::regex!(Rust12, "\\|([^[:alnum:]]*)[\\n[:space:]]", dialect = Rust);
fn rust_count_12(text: &str) -> usize {
    use regexity::Regex as _;
    Rust12.count(text)
}
regexity::regex!(
    Native13,
    "\\|([^[:alnum:]]*)[^[:space:]]+[\\n[:space:]]",
    dialect = Pcre
);
fn native_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Native13.count(text)
}
regexity::regex!(
    Rust13,
    "\\|([^[:alnum:]]*)[^[:space:]]+[\\n[:space:]]",
    dialect = Rust
);
fn rust_count_13(text: &str) -> usize {
    use regexity::Regex as _;
    Rust13.count(text)
}
regexity::regex!(Native14, "path=(?<path>[\\w/\\-.]*)[\\d:]*", dialect = Pcre);
fn native_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Native14.count(text)
}
regexity::regex!(Rust14, "path=(?<path>[\\w/\\-.]*)[\\d:]*", dialect = Rust);
fn rust_count_14(text: &str) -> usize {
    use regexity::Regex as _;
    Rust14.count(text)
}
regexity::regex!(Native15, "foreignKey\\((\\w*)\\s?(\\w*)\\)", dialect = Pcre);
fn native_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Native15.count(text)
}
regexity::regex!(Rust15, "foreignKey\\((\\w*)\\s?(\\w*)\\)", dialect = Rust);
fn rust_count_15(text: &str) -> usize {
    use regexity::Regex as _;
    Rust15.count(text)
}
regexity::regex!(Native16, "!\\[([^\\]]*)\\]\\(([^)]+)\\)", dialect = Pcre);
fn native_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Native16.count(text)
}
regexity::regex!(Rust16, "!\\[([^\\]]*)\\]\\(([^)]+)\\)", dialect = Rust);
fn rust_count_16(text: &str) -> usize {
    use regexity::Regex as _;
    Rust16.count(text)
}
regexity::regex!(Native17, "'([^']*)'(.*)", dialect = Pcre);
fn native_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Native17.count(text)
}
regexity::regex!(Rust17, "'([^']*)'(.*)", dialect = Rust);
fn rust_count_17(text: &str) -> usize {
    use regexity::Regex as _;
    Rust17.count(text)
}
regexity::regex!(
    Native18,
    "<c o=\"([^\"]*)\" l=\"([^\"]*)\" s=\"([^\"]*)\">([^<]*)<\\/c>",
    dialect = Pcre
);
fn native_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Native18.count(text)
}
regexity::regex!(
    Rust18,
    "<c o=\"([^\"]*)\" l=\"([^\"]*)\" s=\"([^\"]*)\">([^<]*)<\\/c>",
    dialect = Rust
);
fn rust_count_18(text: &str) -> usize {
    use regexity::Regex as _;
    Rust18.count(text)
}
regexity::regex!(Native19, "\\[([^\\]]*)\\]\\(([^)]*)\\)", dialect = Pcre);
fn native_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Native19.count(text)
}
regexity::regex!(Rust19, "\\[([^\\]]*)\\]\\(([^)]*)\\)", dialect = Rust);
fn rust_count_19(text: &str) -> usize {
    use regexity::Regex as _;
    Rust19.count(text)
}
regexity::regex!(Native20, "href=\"([^\"]*)&amp;([^\"]*)\"", dialect = Pcre);
fn native_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Native20.count(text)
}
regexity::regex!(Rust20, "href=\"([^\"]*)&amp;([^\"]*)\"", dialect = Rust);
fn rust_count_20(text: &str) -> usize {
    use regexity::Regex as _;
    Rust20.count(text)
}
regexity::regex!(Native21, "/\\* LIMIT (\\d*) (\\d*) \\*/", dialect = Pcre);
fn native_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Native21.count(text)
}
regexity::regex!(Rust21, "/\\* LIMIT (\\d*) (\\d*) \\*/", dialect = Rust);
fn rust_count_21(text: &str) -> usize {
    use regexity::Regex as _;
    Rust21.count(text)
}
regexity::regex!(
    Native22,
    "<span data-big-pipe-placeholder-id=\"([^\"]*)\">",
    dialect = Pcre
);
fn native_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Native22.count(text)
}
regexity::regex!(
    Rust22,
    "<span data-big-pipe-placeholder-id=\"([^\"]*)\">",
    dialect = Rust
);
fn rust_count_22(text: &str) -> usize {
    use regexity::Regex as _;
    Rust22.count(text)
}
regexity::regex!(Native23, "\\[ ([^\\]]*)\\]", dialect = Pcre);
fn native_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Native23.count(text)
}
regexity::regex!(Rust23, "\\[ ([^\\]]*)\\]", dialect = Rust);
fn rust_count_23(text: &str) -> usize {
    use regexity::Regex as _;
    Rust23.count(text)
}
regexity::regex!(Native24, "<p><blockquote([^>]*)>", dialect = Pcre);
fn native_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Native24.count(text)
}
regexity::regex!(Rust24, "<p><blockquote([^>]*)>", dialect = Rust);
fn rust_count_24(text: &str) -> usize {
    use regexity::Regex as _;
    Rust24.count(text)
}
regexity::regex!(Native25, "href=\"#(.*)\">", dialect = Pcre);
fn native_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Native25.count(text)
}
regexity::regex!(Rust25, "href=\"#(.*)\">", dialect = Rust);
fn rust_count_25(text: &str) -> usize {
    use regexity::Regex as _;
    Rust25.count(text)
}
regexity::regex!(Native26, "body\\{background-color:(.*);", dialect = Pcre);
fn native_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Native26.count(text)
}
regexity::regex!(Rust26, "body\\{background-color:(.*);", dialect = Rust);
fn rust_count_26(text: &str) -> usize {
    use regexity::Regex as _;
    Rust26.count(text)
}
regexity::regex!(Native27, "\\x1b\\[([\\d;]*)m", dialect = Pcre);
fn native_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Native27.count(text)
}
regexity::regex!(Rust27, "\\x1b\\[([\\d;]*)m", dialect = Rust);
fn rust_count_27(text: &str) -> usize {
    use regexity::Regex as _;
    Rust27.count(text)
}
regexity::regex!(Native28, "@\\[mark]\\(([^)]*)\\)", dialect = Pcre);
fn native_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Native28.count(text)
}
regexity::regex!(Rust28, "@\\[mark]\\(([^)]*)\\)", dialect = Rust);
fn rust_count_28(text: &str) -> usize {
    use regexity::Regex as _;
    Rust28.count(text)
}
regexity::regex!(Native29, "/\\* LIMIT (\\d*) \\*/", dialect = Pcre);
fn native_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Native29.count(text)
}
regexity::regex!(Rust29, "/\\* LIMIT (\\d*) \\*/", dialect = Rust);
fn rust_count_29(text: &str) -> usize {
    use regexity::Regex as _;
    Rust29.count(text)
}
regexity::regex!(
    Native30,
    "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'import_export_profile\\.uniq\\.import_export_profile\\.technical_name'",
    dialect = Pcre
);
fn native_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Native30.count(text)
}
regexity::regex!(
    Rust30,
    "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'import_export_profile\\.uniq\\.import_export_profile\\.technical_name'",
    dialect = Rust
);
fn rust_count_30(text: &str) -> usize {
    use regexity::Regex as _;
    Rust30.count(text)
}
regexity::regex!(
    Native31,
    "CREATE TABLE IF NOT EXISTS `(.*)` \\(",
    dialect = Pcre
);
fn native_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Native31.count(text)
}
regexity::regex!(
    Rust31,
    "CREATE TABLE IF NOT EXISTS `(.*)` \\(",
    dialect = Rust
);
fn rust_count_31(text: &str) -> usize {
    use regexity::Regex as _;
    Rust31.count(text)
}
static ENTRIES: [support::Entry; 32usize] = [
    support::Entry {
        local: 0usize,
        index: 5121usize,
        id: "2b3d828e5fd8e2d2",
        pattern: "Revision: (\\S*)",
        engine: "Perl Regexp",
        url: "https://github.com/oetiker/SmokePing/blob/54e23d2e48841e1579853dd45d0ed934965ef80a/bin/smokeinfo",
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
        index: 4748usize,
        id: "32467218a4ff1662",
        pattern: "CREATE TABLE ([^ ]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/upgrade.php",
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
        index: 13518usize,
        id: "34fe345e0ac35282",
        pattern: "link currently points to (.*)",
        engine: "Ruby Onigmo",
        url: "https://github.com/chef/chef/blob/7660208e142a6c48eaee90b27a19e4f88624bee0/lib/chef/resource/alternatives.rb",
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
        index: 13091usize,
        id: "63938a611bcc6d81",
        pattern: "authors/id/(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/miyagawa/cpanminus/blob/c146b5b5f3426f9c957db929e39703ec5e1ec9a9/Menlo-Legacy/lib/Menlo/CLI/Compat.pm",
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
        index: 4747usize,
        id: "69fcb0f9177c540d",
        pattern: "CREATE DATABASE ([^ ]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/upgrade.php",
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
        index: 4804usize,
        id: "a67dce5c533a1623",
        pattern: "DidRemove: (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/Client.pm",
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
        index: 4435usize,
        id: "ac9a916a9302bf6f",
        pattern: "<p><\\/p>(.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/bcit-ci/CodeIgniter/blob/3658d731eaabe6117298a105ffb5b9dd59e190ce/system/libraries/Typography.php",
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
        index: 4772usize,
        id: "acd2faf9c3d3ccd1",
        pattern: "Cleavage site predictions (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bioperl/bioperl-live/blob/e0c4fec81a3e26157ce2e60facc6711595165c78/lib/Bio/Tools/TargetP.pm",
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
        index: 5204usize,
        id: "b8d415b1da66efcb",
        pattern: "UPDATE ([^ ]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/upgrade.php",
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
        index: 4806usize,
        id: "cc13bec4d81dcaa7",
        pattern: "DidSet: (.*)",
        engine: "Perl Regexp",
        url: "https://github.com/apache/spamassassin/blob/1b0e6cbed712745b9f564d71e0a2771e2d988a3b/lib/Mail/SpamAssassin/Client.pm",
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
        index: 4901usize,
        id: "d5f82c3c044dc91d",
        pattern: "INSERT INTO ([^ ]*)",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-admin/includes/upgrade.php",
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
        index: 13558usize,
        id: "f4ff3acb95a3d408",
        pattern: "module: (.*)",
        engine: "PHP PCRE2",
        url: "https://github.com/PrestaShop/PrestaShop/blob/240824bcc7d68af4651202816394296651ab013d/classes/module/Module.php",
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
        index: 8545usize,
        id: "7618356db7ed17a9",
        pattern: "\\|([^[:alnum:]]*)[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 8546usize,
        id: "0c9761ee321e32f6",
        pattern: "\\|([^[:alnum:]]*)[^[:space:]]+[\\n[:space:]]",
        engine: "Oniguruma (TextMate grammar)",
        url: "https://github.com/d2lang/d2-vscode/blob/23346fb575b1eb309b75a331315d4424e99a2fb1/syntaxes/d2.tmLanguage.json",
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
        index: 13631usize,
        id: "d2d7339242f19d8b",
        pattern: "path=(?<path>[\\w/\\-.]*)[\\d:]*",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/liquid_tags/glitch_tag.rb",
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
        index: 13297usize,
        id: "c912089b508cfc83",
        pattern: "foreignKey\\((\\w*)\\s?(\\w*)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/yiisoft/yii2/blob/66f00d18a29b520f85e8e8f1e32d1e7e7b556cac/framework/console/controllers/MigrateController.php",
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
        index: 256usize,
        id: "93223eb374a8e2c2",
        pattern: "!\\[([^\\]]*)\\]\\(([^)]+)\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/feeds/assemble_article_markdown.rb",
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
        index: 471usize,
        id: "5937297a424b6d50",
        pattern: "'([^']*)'(.*)",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Mysql.pm",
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
        index: 4379usize,
        id: "3302633037c529f1",
        pattern: "<c o=\"([^\"]*)\" l=\"([^\"]*)\" s=\"([^\"]*)\">([^<]*)<\\/c>",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/program/lib/Roundcube/spellchecker/googie.php",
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
        index: 7351usize,
        id: "bc93465d3a617f0c",
        pattern: "\\[([^\\]]*)\\]\\(([^)]*)\\)",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/services/markdown_processor/parser.rb",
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
        index: 13359usize,
        id: "eb64b4408898cf18",
        pattern: "href=\"([^\"]*)&amp;([^\"]*)\"",
        engine: "Ruby Onigmo",
        url: "https://github.com/forem/forem/blob/e42bbe20603b18de948f38532650e7a11694af92/app/models/billboard.rb",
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
        index: 3599usize,
        id: "ff260267774c5ec8",
        pattern: "/\\* LIMIT (\\d*) (\\d*) \\*/",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Oracle.pm",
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
        index: 4462usize,
        id: "0962f32ad9986023",
        pattern: "<span data-big-pipe-placeholder-id=\"([^\"]*)\">",
        engine: "PHP PCRE2",
        url: "https://github.com/drupal/drupal/blob/02579164af871a3c0bd72addf198c7adc303b76b/core/modules/big_pipe/src/Render/BigPipe.php",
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
        index: 7312usize,
        id: "0c3985b8f0e2fb3f",
        pattern: "\\[ ([^\\]]*)\\]",
        engine: "PHP PCRE2",
        url: "https://github.com/roundcube/roundcubemail/blob/3283b0e9e86f38e73d8f3736857d48ab9c175867/plugins/managesieve/lib/Roundcube/rcube_sieve_vacation.php",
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
        index: 4436usize,
        id: "4dcabd4755021ffd",
        pattern: "<p><blockquote([^>]*)>",
        engine: "PHP PCRE2",
        url: "https://github.com/WordPress/wordpress-develop/blob/3f5fdc537810c3b11f8084f3d35398edad5f8f35/src/wp-includes/formatting.php",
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
        index: 13357usize,
        id: "52a7f58b58652fe3",
        pattern: "href=\"#(.*)\">",
        engine: "Perl Regexp",
        url: "https://github.com/Perl/perl5/blob/5471ee4780a9d8b494a14df68e23d585ed0a6166/installhtml",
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
        index: 13112usize,
        id: "5f7d17649d74f368",
        pattern: "body\\{background-color:(.*);",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Storefront/Theme/Validator/SCSSValidator.php",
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
        index: 8412usize,
        id: "65ab7b53e2dbb912",
        pattern: "\\x1b\\[([\\d;]*)m",
        engine: "PHP PCRE2",
        url: "https://github.com/symfony/symfony/blob/93fcc92c8bf9b9e444da19e2e24d801d39634bde/src/Symfony/Component/Tui/Ansi/AnsiUtils.php",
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
        index: 4557usize,
        id: "6891aa55f07efebf",
        pattern: "@\\[mark]\\(([^)]*)\\)",
        engine: "PHP PCRE2",
        url: "https://github.com/MISP/MISP/blob/843b67445060e4da71ebf75cc4a9646c301f749d/app/Model/EventReport.php",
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
        index: 3600usize,
        id: "73cbe6eb8d94c151",
        pattern: "/\\* LIMIT (\\d*) \\*/",
        engine: "Perl Regexp",
        url: "https://github.com/bugzilla/bugzilla/blob/5756ec67b506c20ff4b2c32d80e6fcf35e536b76/Bugzilla/DB/Oracle.pm",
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
        index: 5145usize,
        id: "73f0ed474c3b969e",
        pattern: "SQLSTATE\\[23000]: Integrity constraint violation: 1062 Duplicate entry '(?<technicalName>.*)' for key 'import_export_profile\\.uniq\\.import_export_profile\\.technical_name'",
        engine: "PHP PCRE2",
        url: "https://github.com/shopware/shopware/blob/2b5e54f0824ca8225a609e68529712bdcbb696e5/src/Core/Framework/DataAbstractionLayer/TechnicalNameExceptionHandler.php",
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
        index: 4749usize,
        id: "8b287bec70c79358",
        pattern: "CREATE TABLE IF NOT EXISTS `(.*)` \\(",
        engine: "PHP PCRE2",
        url: "https://github.com/phpmyadmin/phpmyadmin/blob/3d9563c5ea5f1b1b8cedc3a5e4dbb5baaa0efde1/src/ConfigStorage/Relation.php",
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
    fn setup_rust_2b3d828e5fd8e2d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_2B3D828E5FD8E2D2,
        GROUP_NAME,
        "count_rust_revision_s_2b3d828e5fd8e2d2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_2b3d828e5fd8e2d2)]
    fn rust_2b3d828e5fd8e2d2(input: support::Input) -> usize {
        let result = rust_count_0(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_2b3d828e5fd8e2d2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_2b3d828e5fd8e2d2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[0usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_2B3D828E5FD8E2D2,
        GROUP_NAME,
        "count_rust_revision_s_2b3d828e5fd8e2d2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_2b3d828e5fd8e2d2)]
    fn reference_2b3d828e5fd8e2d2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_2b3d828e5fd8e2d2"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_32467218a4ff1662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_32467218A4FF1662,
        GROUP_NAME,
        "count_rust_create_table_32467218a4ff1662"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::space_run(args = (8usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::alternating(args = (10usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_32467218a4ff1662)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_32467218a4ff1662)]
    fn rust_32467218a4ff1662(input: support::Input) -> usize {
        let result = rust_count_1(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_32467218a4ff1662"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_32467218a4ff1662(regime: usize) -> support::Input {
        support::setup(&ENTRIES[1usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_32467218A4FF1662,
        GROUP_NAME,
        "count_rust_create_table_32467218a4ff1662"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_32467218a4ff1662)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_32467218a4ff1662)]
    fn reference_32467218a4ff1662(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_32467218a4ff1662"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_34fe345e0ac35282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_34FE345E0AC35282,
        GROUP_NAME,
        "count_rust_link_currently_points_to_34fe345e0ac35282"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::space_run(args = (8usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::alternating(args = (10usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_34fe345e0ac35282)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_34fe345e0ac35282)]
    fn rust_34fe345e0ac35282(input: support::Input) -> usize {
        let result = rust_count_2(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_34fe345e0ac35282"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_34fe345e0ac35282(regime: usize) -> support::Input {
        support::setup(&ENTRIES[2usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_34FE345E0AC35282,
        GROUP_NAME,
        "count_rust_link_currently_points_to_34fe345e0ac35282"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_34fe345e0ac35282)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_34fe345e0ac35282)]
    fn reference_34fe345e0ac35282(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_34fe345e0ac35282"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_63938a611bcc6d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_63938A611BCC6D81,
        GROUP_NAME,
        "count_rust_authors_id_63938a611bcc6d81"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::space_run(args = (8usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::alternating(args = (10usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_63938a611bcc6d81)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_63938a611bcc6d81)]
    fn rust_63938a611bcc6d81(input: support::Input) -> usize {
        let result = rust_count_3(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_63938a611bcc6d81"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_63938a611bcc6d81(regime: usize) -> support::Input {
        support::setup(&ENTRIES[3usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_63938A611BCC6D81,
        GROUP_NAME,
        "count_rust_authors_id_63938a611bcc6d81"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_63938a611bcc6d81)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_63938a611bcc6d81)]
    fn reference_63938a611bcc6d81(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_63938a611bcc6d81"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_69fcb0f9177c540d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_69FCB0F9177C540D,
        GROUP_NAME,
        "count_rust_create_database_69fcb0f9177c540d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_69fcb0f9177c540d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_69fcb0f9177c540d)]
    fn rust_69fcb0f9177c540d(input: support::Input) -> usize {
        let result = rust_count_4(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_69fcb0f9177c540d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_69fcb0f9177c540d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[4usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_69FCB0F9177C540D,
        GROUP_NAME,
        "count_rust_create_database_69fcb0f9177c540d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_69fcb0f9177c540d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_69fcb0f9177c540d)]
    fn reference_69fcb0f9177c540d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_69fcb0f9177c540d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_a67dce5c533a1623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_A67DCE5C533A1623,
        GROUP_NAME,
        "count_rust_didremove_a67dce5c533a1623"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::space_run(args = (8usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::alternating(args = (10usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_a67dce5c533a1623)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_a67dce5c533a1623)]
    fn rust_a67dce5c533a1623(input: support::Input) -> usize {
        let result = rust_count_5(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_a67dce5c533a1623"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_a67dce5c533a1623(regime: usize) -> support::Input {
        support::setup(&ENTRIES[5usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_A67DCE5C533A1623,
        GROUP_NAME,
        "count_rust_didremove_a67dce5c533a1623"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_a67dce5c533a1623)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_a67dce5c533a1623)]
    fn reference_a67dce5c533a1623(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_a67dce5c533a1623"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ac9a916a9302bf6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_AC9A916A9302BF6F, GROUP_NAME, "count_rust_p_p_ac9a916a9302bf6f")]
    #[bench::empty(args = (0usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ac9a916a9302bf6f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ac9a916a9302bf6f)]
    fn rust_ac9a916a9302bf6f(input: support::Input) -> usize {
        let result = rust_count_6(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ac9a916a9302bf6f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ac9a916a9302bf6f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[6usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_AC9A916A9302BF6F,
        GROUP_NAME,
        "count_rust_p_p_ac9a916a9302bf6f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ac9a916a9302bf6f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ac9a916a9302bf6f)]
    fn reference_ac9a916a9302bf6f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ac9a916a9302bf6f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_acd2faf9c3d3ccd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_ACD2FAF9C3D3CCD1,
        GROUP_NAME,
        "count_rust_cleavage_site_predictions_acd2faf9c3d3ccd1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_acd2faf9c3d3ccd1)]
    fn rust_acd2faf9c3d3ccd1(input: support::Input) -> usize {
        let result = rust_count_7(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_acd2faf9c3d3ccd1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_acd2faf9c3d3ccd1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[7usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_ACD2FAF9C3D3CCD1,
        GROUP_NAME,
        "count_rust_cleavage_site_predictions_acd2faf9c3d3ccd1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_acd2faf9c3d3ccd1)]
    fn reference_acd2faf9c3d3ccd1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_acd2faf9c3d3ccd1"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_b8d415b1da66efcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_B8D415B1DA66EFCB,
        GROUP_NAME,
        "count_rust_update_b8d415b1da66efcb"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::space_run(args = (8usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::alternating(args = (10usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_b8d415b1da66efcb)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_b8d415b1da66efcb)]
    fn rust_b8d415b1da66efcb(input: support::Input) -> usize {
        let result = rust_count_8(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_b8d415b1da66efcb"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_b8d415b1da66efcb(regime: usize) -> support::Input {
        support::setup(&ENTRIES[8usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_B8D415B1DA66EFCB,
        GROUP_NAME,
        "count_rust_update_b8d415b1da66efcb"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_b8d415b1da66efcb)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_b8d415b1da66efcb)]
    fn reference_b8d415b1da66efcb(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_b8d415b1da66efcb"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_cc13bec4d81dcaa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_CC13BEC4D81DCAA7,
        GROUP_NAME,
        "count_rust_didset_cc13bec4d81dcaa7"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::space_run(args = (8usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::alternating(args = (10usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_cc13bec4d81dcaa7)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_cc13bec4d81dcaa7)]
    fn rust_cc13bec4d81dcaa7(input: support::Input) -> usize {
        let result = rust_count_9(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_cc13bec4d81dcaa7"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_cc13bec4d81dcaa7(regime: usize) -> support::Input {
        support::setup(&ENTRIES[9usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_CC13BEC4D81DCAA7,
        GROUP_NAME,
        "count_rust_didset_cc13bec4d81dcaa7"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_cc13bec4d81dcaa7)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_cc13bec4d81dcaa7)]
    fn reference_cc13bec4d81dcaa7(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_cc13bec4d81dcaa7"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d5f82c3c044dc91d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D5F82C3C044DC91D,
        GROUP_NAME,
        "count_rust_insert_into_d5f82c3c044dc91d"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d5f82c3c044dc91d)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d5f82c3c044dc91d)]
    fn rust_d5f82c3c044dc91d(input: support::Input) -> usize {
        let result = rust_count_10(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d5f82c3c044dc91d"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d5f82c3c044dc91d(regime: usize) -> support::Input {
        support::setup(&ENTRIES[10usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D5F82C3C044DC91D,
        GROUP_NAME,
        "count_rust_insert_into_d5f82c3c044dc91d"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d5f82c3c044dc91d)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d5f82c3c044dc91d)]
    fn reference_d5f82c3c044dc91d(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d5f82c3c044dc91d"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_f4ff3acb95a3d408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_F4FF3ACB95A3D408,
        GROUP_NAME,
        "count_rust_module_f4ff3acb95a3d408"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::space_run(args = (8usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::alternating(args = (10usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_f4ff3acb95a3d408)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_f4ff3acb95a3d408)]
    fn rust_f4ff3acb95a3d408(input: support::Input) -> usize {
        let result = rust_count_11(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_f4ff3acb95a3d408"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_f4ff3acb95a3d408(regime: usize) -> support::Input {
        support::setup(&ENTRIES[11usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_F4FF3ACB95A3D408,
        GROUP_NAME,
        "count_rust_module_f4ff3acb95a3d408"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_f4ff3acb95a3d408)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_f4ff3acb95a3d408)]
    fn reference_f4ff3acb95a3d408(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_f4ff3acb95a3d408"
        );
        std::hint::black_box(result)
    }
    fn setup_native_7618356db7ed17a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_7618356DB7ED17A9,
        GROUP_NAME,
        "count_pcre_alnum_n_space_7618356db7ed17a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::zero_run(args = (7usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::space_run(args = (8usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::newline_run(args = (9usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::alternating(args = (10usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_7618356db7ed17a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_7618356db7ed17a9)]
    fn native_7618356db7ed17a9(input: support::Input) -> usize {
        let result = native_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_7618356db7ed17a9"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_7618356db7ed17a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_7618356DB7ED17A9,
        GROUP_NAME,
        "count_rust_alnum_n_space_7618356db7ed17a9"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::space_run(args = (8usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::alternating(args = (10usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_7618356db7ed17a9)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_7618356db7ed17a9)]
    fn rust_7618356db7ed17a9(input: support::Input) -> usize {
        let result = rust_count_12(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_7618356db7ed17a9"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_7618356db7ed17a9(regime: usize) -> support::Input {
        support::setup(&ENTRIES[12usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_7618356DB7ED17A9,
        GROUP_NAME,
        "count_rust_alnum_n_space_7618356db7ed17a9"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_7618356db7ed17a9)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_7618356db7ed17a9)]
    fn reference_7618356db7ed17a9(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_7618356db7ed17a9"
        );
        std::hint::black_box(result)
    }
    fn setup_native_0c9761ee321e32f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_0C9761EE321E32F6,
        GROUP_NAME,
        "count_pcre_alnum_space_n_space_0c9761ee321e32f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::zero_run(args = (7usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::space_run(args = (8usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::newline_run(args = (9usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::alternating(args = (10usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_0c9761ee321e32f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_0c9761ee321e32f6)]
    fn native_0c9761ee321e32f6(input: support::Input) -> usize {
        let result = native_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_0c9761ee321e32f6"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c9761ee321e32f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C9761EE321E32F6,
        GROUP_NAME,
        "count_rust_alnum_space_n_space_0c9761ee321e32f6"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c9761ee321e32f6)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c9761ee321e32f6)]
    fn rust_0c9761ee321e32f6(input: support::Input) -> usize {
        let result = rust_count_13(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c9761ee321e32f6"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c9761ee321e32f6(regime: usize) -> support::Input {
        support::setup(&ENTRIES[13usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C9761EE321E32F6,
        GROUP_NAME,
        "count_rust_alnum_space_n_space_0c9761ee321e32f6"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c9761ee321e32f6)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c9761ee321e32f6)]
    fn reference_0c9761ee321e32f6(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c9761ee321e32f6"
        );
        std::hint::black_box(result)
    }
    fn setup_native_d2d7339242f19d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_D2D7339242F19D8B,
        GROUP_NAME,
        "count_pcre_path_path_w_d_d2d7339242f19d8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::zero_run(args = (7usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::space_run(args = (8usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::newline_run(args = (9usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::alternating(args = (10usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_d2d7339242f19d8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_d2d7339242f19d8b)]
    fn native_d2d7339242f19d8b(input: support::Input) -> usize {
        let result = native_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_d2d7339242f19d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_d2d7339242f19d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_D2D7339242F19D8B,
        GROUP_NAME,
        "count_rust_path_path_w_d_d2d7339242f19d8b"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::space_run(args = (8usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::alternating(args = (10usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_d2d7339242f19d8b)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_d2d7339242f19d8b)]
    fn rust_d2d7339242f19d8b(input: support::Input) -> usize {
        let result = rust_count_14(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_d2d7339242f19d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_d2d7339242f19d8b(regime: usize) -> support::Input {
        support::setup(&ENTRIES[14usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_D2D7339242F19D8B,
        GROUP_NAME,
        "count_rust_path_path_w_d_d2d7339242f19d8b"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_d2d7339242f19d8b)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_d2d7339242f19d8b)]
    fn reference_d2d7339242f19d8b(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_d2d7339242f19d8b"
        );
        std::hint::black_box(result)
    }
    fn setup_native_c912089b508cfc83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_C912089B508CFC83,
        GROUP_NAME,
        "count_pcre_foreignkey_w_s_w_c912089b508cfc83"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_c912089b508cfc83)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_c912089b508cfc83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_c912089b508cfc83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_c912089b508cfc83)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_c912089b508cfc83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_c912089b508cfc83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_c912089b508cfc83)]
    #[bench::zero_run(args = (7usize), setup = setup_native_c912089b508cfc83)]
    #[bench::space_run(args = (8usize), setup = setup_native_c912089b508cfc83)]
    #[bench::newline_run(args = (9usize), setup = setup_native_c912089b508cfc83)]
    #[bench::alternating(args = (10usize), setup = setup_native_c912089b508cfc83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_c912089b508cfc83)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_c912089b508cfc83)]
    fn native_c912089b508cfc83(input: support::Input) -> usize {
        let result = native_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_c912089b508cfc83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_c912089b508cfc83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_C912089B508CFC83,
        GROUP_NAME,
        "count_rust_foreignkey_w_s_w_c912089b508cfc83"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::space_run(args = (8usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::alternating(args = (10usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_c912089b508cfc83)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_c912089b508cfc83)]
    fn rust_c912089b508cfc83(input: support::Input) -> usize {
        let result = rust_count_15(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_c912089b508cfc83"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_c912089b508cfc83(regime: usize) -> support::Input {
        support::setup(&ENTRIES[15usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_C912089B508CFC83,
        GROUP_NAME,
        "count_rust_foreignkey_w_s_w_c912089b508cfc83"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_c912089b508cfc83)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_c912089b508cfc83)]
    fn reference_c912089b508cfc83(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_c912089b508cfc83"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_93223eb374a8e2c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_93223EB374A8E2C2,
        GROUP_NAME,
        "count_rust_pattern_93223eb374a8e2c2"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::space_run(args = (8usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::alternating(args = (10usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_93223eb374a8e2c2)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_93223eb374a8e2c2)]
    fn rust_93223eb374a8e2c2(input: support::Input) -> usize {
        let result = rust_count_16(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_93223eb374a8e2c2"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_93223eb374a8e2c2(regime: usize) -> support::Input {
        support::setup(&ENTRIES[16usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_93223EB374A8E2C2,
        GROUP_NAME,
        "count_rust_pattern_93223eb374a8e2c2"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_93223eb374a8e2c2)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_93223eb374a8e2c2)]
    fn reference_93223eb374a8e2c2(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_93223eb374a8e2c2"
        );
        std::hint::black_box(result)
    }
    fn setup_native_5937297a424b6d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_5937297A424B6D50,
        GROUP_NAME,
        "count_pcre_pattern_5937297a424b6d50"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_5937297a424b6d50)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_5937297a424b6d50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_5937297a424b6d50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_5937297a424b6d50)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_5937297a424b6d50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_5937297a424b6d50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_5937297a424b6d50)]
    #[bench::zero_run(args = (7usize), setup = setup_native_5937297a424b6d50)]
    #[bench::space_run(args = (8usize), setup = setup_native_5937297a424b6d50)]
    #[bench::newline_run(args = (9usize), setup = setup_native_5937297a424b6d50)]
    #[bench::alternating(args = (10usize), setup = setup_native_5937297a424b6d50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_5937297a424b6d50)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_5937297a424b6d50)]
    fn native_5937297a424b6d50(input: support::Input) -> usize {
        let result = native_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_5937297a424b6d50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5937297a424b6d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5937297A424B6D50,
        GROUP_NAME,
        "count_rust_pattern_5937297a424b6d50"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5937297a424b6d50)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5937297a424b6d50)]
    fn rust_5937297a424b6d50(input: support::Input) -> usize {
        let result = rust_count_17(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5937297a424b6d50"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5937297a424b6d50(regime: usize) -> support::Input {
        support::setup(&ENTRIES[17usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5937297A424B6D50,
        GROUP_NAME,
        "count_rust_pattern_5937297a424b6d50"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5937297a424b6d50)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5937297a424b6d50)]
    fn reference_5937297a424b6d50(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5937297a424b6d50"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_3302633037c529f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_3302633037C529F1,
        GROUP_NAME,
        "count_rust_c_o_l_s_3302633037c529f1"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_3302633037c529f1)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_3302633037c529f1)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_3302633037c529f1)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_3302633037c529f1)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_3302633037c529f1)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_3302633037c529f1)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_3302633037c529f1)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_3302633037c529f1)]
    #[bench::space_run(args = (8usize), setup = setup_rust_3302633037c529f1)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_3302633037c529f1)]
    #[bench::alternating(args = (10usize), setup = setup_rust_3302633037c529f1)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_3302633037c529f1)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_3302633037c529f1)]
    fn rust_3302633037c529f1(input: support::Input) -> usize {
        let result = rust_count_18(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_3302633037c529f1"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_3302633037c529f1(regime: usize) -> support::Input {
        support::setup(&ENTRIES[18usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_3302633037C529F1,
        GROUP_NAME,
        "count_rust_c_o_l_s_3302633037c529f1"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_3302633037c529f1)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_3302633037c529f1)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_3302633037c529f1)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_3302633037c529f1)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_3302633037c529f1)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_3302633037c529f1)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_3302633037c529f1)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_3302633037c529f1)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_3302633037c529f1)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_3302633037c529f1)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_3302633037c529f1)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_3302633037c529f1)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_3302633037c529f1)]
    fn reference_3302633037c529f1(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_3302633037c529f1"
        );
        std::hint::black_box(result)
    }
    fn setup_native_bc93465d3a617f0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_BC93465D3A617F0C,
        GROUP_NAME,
        "count_pcre_pattern_bc93465d3a617f0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::zero_run(args = (7usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::space_run(args = (8usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::newline_run(args = (9usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::alternating(args = (10usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_bc93465d3a617f0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_bc93465d3a617f0c)]
    fn native_bc93465d3a617f0c(input: support::Input) -> usize {
        let result = native_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_bc93465d3a617f0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_bc93465d3a617f0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_BC93465D3A617F0C,
        GROUP_NAME,
        "count_rust_pattern_bc93465d3a617f0c"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::space_run(args = (8usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::alternating(args = (10usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_bc93465d3a617f0c)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_bc93465d3a617f0c)]
    fn rust_bc93465d3a617f0c(input: support::Input) -> usize {
        let result = rust_count_19(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_bc93465d3a617f0c"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_bc93465d3a617f0c(regime: usize) -> support::Input {
        support::setup(&ENTRIES[19usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_BC93465D3A617F0C,
        GROUP_NAME,
        "count_rust_pattern_bc93465d3a617f0c"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_bc93465d3a617f0c)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_bc93465d3a617f0c)]
    fn reference_bc93465d3a617f0c(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_bc93465d3a617f0c"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_eb64b4408898cf18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_EB64B4408898CF18,
        GROUP_NAME,
        "count_rust_href_amp_eb64b4408898cf18"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::space_run(args = (8usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::alternating(args = (10usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_eb64b4408898cf18)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_eb64b4408898cf18)]
    fn rust_eb64b4408898cf18(input: support::Input) -> usize {
        let result = rust_count_20(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_eb64b4408898cf18"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_eb64b4408898cf18(regime: usize) -> support::Input {
        support::setup(&ENTRIES[20usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_EB64B4408898CF18,
        GROUP_NAME,
        "count_rust_href_amp_eb64b4408898cf18"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_eb64b4408898cf18)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_eb64b4408898cf18)]
    fn reference_eb64b4408898cf18(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_eb64b4408898cf18"
        );
        std::hint::black_box(result)
    }
    fn setup_native_ff260267774c5ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_FF260267774C5EC8,
        GROUP_NAME,
        "count_pcre_limit_d_d_ff260267774c5ec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::zero_run(args = (7usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::space_run(args = (8usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::newline_run(args = (9usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::alternating(args = (10usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_ff260267774c5ec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_ff260267774c5ec8)]
    fn native_ff260267774c5ec8(input: support::Input) -> usize {
        let result = native_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_ff260267774c5ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_ff260267774c5ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_FF260267774C5EC8,
        GROUP_NAME,
        "count_rust_limit_d_d_ff260267774c5ec8"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::space_run(args = (8usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::alternating(args = (10usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_ff260267774c5ec8)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_ff260267774c5ec8)]
    fn rust_ff260267774c5ec8(input: support::Input) -> usize {
        let result = rust_count_21(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_ff260267774c5ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_ff260267774c5ec8(regime: usize) -> support::Input {
        support::setup(&ENTRIES[21usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_FF260267774C5EC8,
        GROUP_NAME,
        "count_rust_limit_d_d_ff260267774c5ec8"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_ff260267774c5ec8)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_ff260267774c5ec8)]
    fn reference_ff260267774c5ec8(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_ff260267774c5ec8"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0962f32ad9986023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0962F32AD9986023,
        GROUP_NAME,
        "count_rust_span_data_big_pipe_0962f32ad9986023"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0962f32ad9986023)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0962f32ad9986023)]
    fn rust_0962f32ad9986023(input: support::Input) -> usize {
        let result = rust_count_22(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0962f32ad9986023"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0962f32ad9986023(regime: usize) -> support::Input {
        support::setup(&ENTRIES[22usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0962F32AD9986023,
        GROUP_NAME,
        "count_rust_span_data_big_pipe_0962f32ad9986023"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0962f32ad9986023)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0962f32ad9986023)]
    fn reference_0962f32ad9986023(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0962f32ad9986023"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_0c3985b8f0e2fb3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_0C3985B8F0E2FB3F,
        GROUP_NAME,
        "count_rust_pattern_0c3985b8f0e2fb3f"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::space_run(args = (8usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::alternating(args = (10usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_0c3985b8f0e2fb3f)]
    fn rust_0c3985b8f0e2fb3f(input: support::Input) -> usize {
        let result = rust_count_23(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_0c3985b8f0e2fb3f"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_0c3985b8f0e2fb3f(regime: usize) -> support::Input {
        support::setup(&ENTRIES[23usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_0C3985B8F0E2FB3F,
        GROUP_NAME,
        "count_rust_pattern_0c3985b8f0e2fb3f"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_0c3985b8f0e2fb3f)]
    fn reference_0c3985b8f0e2fb3f(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_0c3985b8f0e2fb3f"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_4dcabd4755021ffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_4DCABD4755021FFD,
        GROUP_NAME,
        "count_rust_p_blockquote_4dcabd4755021ffd"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::space_run(args = (8usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::alternating(args = (10usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_4dcabd4755021ffd)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_4dcabd4755021ffd)]
    fn rust_4dcabd4755021ffd(input: support::Input) -> usize {
        let result = rust_count_24(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_4dcabd4755021ffd"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_4dcabd4755021ffd(regime: usize) -> support::Input {
        support::setup(&ENTRIES[24usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_4DCABD4755021FFD,
        GROUP_NAME,
        "count_rust_p_blockquote_4dcabd4755021ffd"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_4dcabd4755021ffd)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_4dcabd4755021ffd)]
    fn reference_4dcabd4755021ffd(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_4dcabd4755021ffd"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_52a7f58b58652fe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_52A7F58B58652FE3, GROUP_NAME, "count_rust_href_52a7f58b58652fe3")]
    #[bench::empty(args = (0usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::space_run(args = (8usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::alternating(args = (10usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_52a7f58b58652fe3)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_52a7f58b58652fe3)]
    fn rust_52a7f58b58652fe3(input: support::Input) -> usize {
        let result = rust_count_25(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_52a7f58b58652fe3"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_52a7f58b58652fe3(regime: usize) -> support::Input {
        support::setup(&ENTRIES[25usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_52A7F58B58652FE3,
        GROUP_NAME,
        "count_rust_href_52a7f58b58652fe3"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_52a7f58b58652fe3)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_52a7f58b58652fe3)]
    fn reference_52a7f58b58652fe3(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_52a7f58b58652fe3"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_5f7d17649d74f368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_5F7D17649D74F368,
        GROUP_NAME,
        "count_rust_body_background_color_5f7d17649d74f368"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::space_run(args = (8usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::alternating(args = (10usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_5f7d17649d74f368)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_5f7d17649d74f368)]
    fn rust_5f7d17649d74f368(input: support::Input) -> usize {
        let result = rust_count_26(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_5f7d17649d74f368"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_5f7d17649d74f368(regime: usize) -> support::Input {
        support::setup(&ENTRIES[26usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_5F7D17649D74F368,
        GROUP_NAME,
        "count_rust_body_background_color_5f7d17649d74f368"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_5f7d17649d74f368)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_5f7d17649d74f368)]
    fn reference_5f7d17649d74f368(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_5f7d17649d74f368"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_65ab7b53e2dbb912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_65AB7B53E2DBB912,
        GROUP_NAME,
        "count_rust_x1b_d_m_65ab7b53e2dbb912"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::space_run(args = (8usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::alternating(args = (10usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_65ab7b53e2dbb912)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_65ab7b53e2dbb912)]
    fn rust_65ab7b53e2dbb912(input: support::Input) -> usize {
        let result = rust_count_27(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_65ab7b53e2dbb912"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_65ab7b53e2dbb912(regime: usize) -> support::Input {
        support::setup(&ENTRIES[27usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_65AB7B53E2DBB912,
        GROUP_NAME,
        "count_rust_x1b_d_m_65ab7b53e2dbb912"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_65ab7b53e2dbb912)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_65ab7b53e2dbb912)]
    fn reference_65ab7b53e2dbb912(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_65ab7b53e2dbb912"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_6891aa55f07efebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "rust", regime)
    }
    #[metabench::benchmark(RUST_6891AA55F07EFEBF, GROUP_NAME, "count_rust_mark_6891aa55f07efebf")]
    #[bench::empty(args = (0usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::space_run(args = (8usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::alternating(args = (10usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_6891aa55f07efebf)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_6891aa55f07efebf)]
    fn rust_6891aa55f07efebf(input: support::Input) -> usize {
        let result = rust_count_28(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_6891aa55f07efebf"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_6891aa55f07efebf(regime: usize) -> support::Input {
        support::setup(&ENTRIES[28usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_6891AA55F07EFEBF,
        GROUP_NAME,
        "count_rust_mark_6891aa55f07efebf"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_6891aa55f07efebf)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_6891aa55f07efebf)]
    fn reference_6891aa55f07efebf(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_6891aa55f07efebf"
        );
        std::hint::black_box(result)
    }
    fn setup_native_73cbe6eb8d94c151(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "native", regime)
    }
    #[metabench::benchmark(
        NATIVE_73CBE6EB8D94C151,
        GROUP_NAME,
        "count_pcre_limit_d_73cbe6eb8d94c151"
    )]
    #[bench::empty(args = (0usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::pattern_text(args = (1usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::ascii_prose(args = (2usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::unicode_prose(args = (3usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::a_run_256(args = (4usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::a_run_4096(args = (5usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::a_run_65536(args = (6usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::zero_run(args = (7usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::space_run(args = (8usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::newline_run(args = (9usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::alternating(args = (10usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::literal_sparse(args = (11usize), setup = setup_native_73cbe6eb8d94c151)]
    #[bench::literal_dense(args = (12usize), setup = setup_native_73cbe6eb8d94c151)]
    fn native_73cbe6eb8d94c151(input: support::Input) -> usize {
        let result = native_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: native_73cbe6eb8d94c151"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73cbe6eb8d94c151(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73CBE6EB8D94C151,
        GROUP_NAME,
        "count_rust_limit_d_73cbe6eb8d94c151"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73cbe6eb8d94c151)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73cbe6eb8d94c151)]
    fn rust_73cbe6eb8d94c151(input: support::Input) -> usize {
        let result = rust_count_29(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73cbe6eb8d94c151"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73cbe6eb8d94c151(regime: usize) -> support::Input {
        support::setup(&ENTRIES[29usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73CBE6EB8D94C151,
        GROUP_NAME,
        "count_rust_limit_d_73cbe6eb8d94c151"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73cbe6eb8d94c151)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73cbe6eb8d94c151)]
    fn reference_73cbe6eb8d94c151(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73cbe6eb8d94c151"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_73f0ed474c3b969e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_73F0ED474C3B969E,
        GROUP_NAME,
        "count_rust_sqlstate_23000_integrity_con_73f0ed474c3b969e"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::space_run(args = (8usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::alternating(args = (10usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_73f0ed474c3b969e)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_73f0ed474c3b969e)]
    fn rust_73f0ed474c3b969e(input: support::Input) -> usize {
        let result = rust_count_30(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_73f0ed474c3b969e"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_73f0ed474c3b969e(regime: usize) -> support::Input {
        support::setup(&ENTRIES[30usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_73F0ED474C3B969E,
        GROUP_NAME,
        "count_rust_sqlstate_23000_integrity_con_73f0ed474c3b969e"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_73f0ed474c3b969e)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_73f0ed474c3b969e)]
    fn reference_73f0ed474c3b969e(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_73f0ed474c3b969e"
        );
        std::hint::black_box(result)
    }
    fn setup_rust_8b287bec70c79358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "rust", regime)
    }
    #[metabench::benchmark(
        RUST_8B287BEC70C79358,
        GROUP_NAME,
        "count_rust_create_table_if_not_8b287bec70c79358"
    )]
    #[bench::empty(args = (0usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::pattern_text(args = (1usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::ascii_prose(args = (2usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::unicode_prose(args = (3usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::a_run_256(args = (4usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::a_run_4096(args = (5usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::a_run_65536(args = (6usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::zero_run(args = (7usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::space_run(args = (8usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::newline_run(args = (9usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::alternating(args = (10usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::literal_sparse(args = (11usize), setup = setup_rust_8b287bec70c79358)]
    #[bench::literal_dense(args = (12usize), setup = setup_rust_8b287bec70c79358)]
    fn rust_8b287bec70c79358(input: support::Input) -> usize {
        let result = rust_count_31(std::hint::black_box(input.text));
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: rust_8b287bec70c79358"
        );
        std::hint::black_box(result)
    }
    fn setup_reference_8b287bec70c79358(regime: usize) -> support::Input {
        support::setup(&ENTRIES[31usize], "reference", regime)
    }
    #[metabench::benchmark(
        REFERENCE_8B287BEC70C79358,
        GROUP_NAME,
        "count_rust_create_table_if_not_8b287bec70c79358"
    )]
    #[bench::empty_competitive(args = (0usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::pattern_text_competitive(args = (1usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::ascii_prose_competitive(args = (2usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::unicode_prose_competitive(args = (3usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::a_run_256_competitive(args = (4usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::a_run_4096_competitive(args = (5usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::a_run_65536_competitive(args = (6usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::zero_run_competitive(args = (7usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::space_run_competitive(args = (8usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::newline_run_competitive(args = (9usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::alternating_competitive(args = (10usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::literal_sparse_competitive(args = (11usize), setup = setup_reference_8b287bec70c79358)]
    #[bench::literal_dense_competitive(args = (12usize), setup = setup_reference_8b287bec70c79358)]
    fn reference_8b287bec70c79358(input: support::Input) -> usize {
        let result = input
            .reference
            .expect("accepted reference")
            .find_iter(std::hint::black_box(input.text))
            .count();
        assert_eq!(
            result, input.expected,
            "count changed during benchmark: reference_8b287bec70c79358"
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
                criterion::BenchmarkId::new(RUST_2B3D828E5FD8E2D2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_2b3d828e5fd8e2d2(regime);
                    bencher.iter(|| rust_2b3d828e5fd8e2d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[0usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_2B3D828E5FD8E2D2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_2b3d828e5fd8e2d2(regime);
                    bencher.iter(|| reference_2b3d828e5fd8e2d2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_32467218A4FF1662.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_32467218a4ff1662(regime);
                    bencher.iter(|| rust_32467218a4ff1662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[1usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_32467218A4FF1662.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_32467218a4ff1662(regime);
                    bencher.iter(|| reference_32467218a4ff1662(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_34FE345E0AC35282.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_34fe345e0ac35282(regime);
                    bencher.iter(|| rust_34fe345e0ac35282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[2usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_34FE345E0AC35282.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_34fe345e0ac35282(regime);
                    bencher.iter(|| reference_34fe345e0ac35282(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_63938A611BCC6D81.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_63938a611bcc6d81(regime);
                    bencher.iter(|| rust_63938a611bcc6d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[3usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_63938A611BCC6D81.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_63938a611bcc6d81(regime);
                    bencher.iter(|| reference_63938a611bcc6d81(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_69FCB0F9177C540D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_69fcb0f9177c540d(regime);
                    bencher.iter(|| rust_69fcb0f9177c540d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[4usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_69FCB0F9177C540D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_69fcb0f9177c540d(regime);
                    bencher.iter(|| reference_69fcb0f9177c540d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_A67DCE5C533A1623.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_a67dce5c533a1623(regime);
                    bencher.iter(|| rust_a67dce5c533a1623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[5usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_A67DCE5C533A1623.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_a67dce5c533a1623(regime);
                    bencher.iter(|| reference_a67dce5c533a1623(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_AC9A916A9302BF6F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ac9a916a9302bf6f(regime);
                    bencher.iter(|| rust_ac9a916a9302bf6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[6usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_AC9A916A9302BF6F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ac9a916a9302bf6f(regime);
                    bencher.iter(|| reference_ac9a916a9302bf6f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_ACD2FAF9C3D3CCD1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_acd2faf9c3d3ccd1(regime);
                    bencher.iter(|| rust_acd2faf9c3d3ccd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[7usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_ACD2FAF9C3D3CCD1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_acd2faf9c3d3ccd1(regime);
                    bencher.iter(|| reference_acd2faf9c3d3ccd1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_B8D415B1DA66EFCB.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_b8d415b1da66efcb(regime);
                    bencher.iter(|| rust_b8d415b1da66efcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[8usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_B8D415B1DA66EFCB.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_b8d415b1da66efcb(regime);
                    bencher.iter(|| reference_b8d415b1da66efcb(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_CC13BEC4D81DCAA7.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_cc13bec4d81dcaa7(regime);
                    bencher.iter(|| rust_cc13bec4d81dcaa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[9usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_CC13BEC4D81DCAA7.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_cc13bec4d81dcaa7(regime);
                    bencher.iter(|| reference_cc13bec4d81dcaa7(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D5F82C3C044DC91D.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d5f82c3c044dc91d(regime);
                    bencher.iter(|| rust_d5f82c3c044dc91d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[10usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D5F82C3C044DC91D.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d5f82c3c044dc91d(regime);
                    bencher.iter(|| reference_d5f82c3c044dc91d(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_F4FF3ACB95A3D408.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_f4ff3acb95a3d408(regime);
                    bencher.iter(|| rust_f4ff3acb95a3d408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[11usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_F4FF3ACB95A3D408.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_f4ff3acb95a3d408(regime);
                    bencher.iter(|| reference_f4ff3acb95a3d408(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_7618356DB7ED17A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_7618356db7ed17a9(regime);
                    bencher.iter(|| native_7618356db7ed17a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_7618356DB7ED17A9.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_7618356db7ed17a9(regime);
                    bencher.iter(|| rust_7618356db7ed17a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[12usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_7618356DB7ED17A9.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_7618356db7ed17a9(regime);
                    bencher.iter(|| reference_7618356db7ed17a9(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_0C9761EE321E32F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_0c9761ee321e32f6(regime);
                    bencher.iter(|| native_0c9761ee321e32f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C9761EE321E32F6.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c9761ee321e32f6(regime);
                    bencher.iter(|| rust_0c9761ee321e32f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[13usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C9761EE321E32F6.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c9761ee321e32f6(regime);
                    bencher.iter(|| reference_0c9761ee321e32f6(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_D2D7339242F19D8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_d2d7339242f19d8b(regime);
                    bencher.iter(|| native_d2d7339242f19d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_D2D7339242F19D8B.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_d2d7339242f19d8b(regime);
                    bencher.iter(|| rust_d2d7339242f19d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[14usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_D2D7339242F19D8B.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_d2d7339242f19d8b(regime);
                    bencher.iter(|| reference_d2d7339242f19d8b(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_C912089B508CFC83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_c912089b508cfc83(regime);
                    bencher.iter(|| native_c912089b508cfc83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_C912089B508CFC83.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_c912089b508cfc83(regime);
                    bencher.iter(|| rust_c912089b508cfc83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[15usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_C912089B508CFC83.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_c912089b508cfc83(regime);
                    bencher.iter(|| reference_c912089b508cfc83(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_93223EB374A8E2C2.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_93223eb374a8e2c2(regime);
                    bencher.iter(|| rust_93223eb374a8e2c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[16usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_93223EB374A8E2C2.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_93223eb374a8e2c2(regime);
                    bencher.iter(|| reference_93223eb374a8e2c2(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_5937297A424B6D50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_5937297a424b6d50(regime);
                    bencher.iter(|| native_5937297a424b6d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5937297A424B6D50.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5937297a424b6d50(regime);
                    bencher.iter(|| rust_5937297a424b6d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[17usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5937297A424B6D50.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5937297a424b6d50(regime);
                    bencher.iter(|| reference_5937297a424b6d50(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_3302633037C529F1.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_3302633037c529f1(regime);
                    bencher.iter(|| rust_3302633037c529f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[18usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_3302633037C529F1.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_3302633037c529f1(regime);
                    bencher.iter(|| reference_3302633037c529f1(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_BC93465D3A617F0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_bc93465d3a617f0c(regime);
                    bencher.iter(|| native_bc93465d3a617f0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_BC93465D3A617F0C.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_bc93465d3a617f0c(regime);
                    bencher.iter(|| rust_bc93465d3a617f0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[19usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_BC93465D3A617F0C.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_bc93465d3a617f0c(regime);
                    bencher.iter(|| reference_bc93465d3a617f0c(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_EB64B4408898CF18.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_eb64b4408898cf18(regime);
                    bencher.iter(|| rust_eb64b4408898cf18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[20usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_EB64B4408898CF18.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_eb64b4408898cf18(regime);
                    bencher.iter(|| reference_eb64b4408898cf18(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_FF260267774C5EC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_ff260267774c5ec8(regime);
                    bencher.iter(|| native_ff260267774c5ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_FF260267774C5EC8.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_ff260267774c5ec8(regime);
                    bencher.iter(|| rust_ff260267774c5ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[21usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_FF260267774C5EC8.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_ff260267774c5ec8(regime);
                    bencher.iter(|| reference_ff260267774c5ec8(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0962F32AD9986023.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0962f32ad9986023(regime);
                    bencher.iter(|| rust_0962f32ad9986023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[22usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0962F32AD9986023.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0962f32ad9986023(regime);
                    bencher.iter(|| reference_0962f32ad9986023(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_0C3985B8F0E2FB3F.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_0c3985b8f0e2fb3f(regime);
                    bencher.iter(|| rust_0c3985b8f0e2fb3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[23usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_0C3985B8F0E2FB3F.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_0c3985b8f0e2fb3f(regime);
                    bencher.iter(|| reference_0c3985b8f0e2fb3f(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_4DCABD4755021FFD.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_4dcabd4755021ffd(regime);
                    bencher.iter(|| rust_4dcabd4755021ffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[24usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_4DCABD4755021FFD.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_4dcabd4755021ffd(regime);
                    bencher.iter(|| reference_4dcabd4755021ffd(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_52A7F58B58652FE3.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_52a7f58b58652fe3(regime);
                    bencher.iter(|| rust_52a7f58b58652fe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[25usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_52A7F58B58652FE3.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_52a7f58b58652fe3(regime);
                    bencher.iter(|| reference_52a7f58b58652fe3(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_5F7D17649D74F368.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_5f7d17649d74f368(regime);
                    bencher.iter(|| rust_5f7d17649d74f368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[26usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_5F7D17649D74F368.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_5f7d17649d74f368(regime);
                    bencher.iter(|| reference_5f7d17649d74f368(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_65AB7B53E2DBB912.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_65ab7b53e2dbb912(regime);
                    bencher.iter(|| rust_65ab7b53e2dbb912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[27usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_65AB7B53E2DBB912.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_65ab7b53e2dbb912(regime);
                    bencher.iter(|| reference_65ab7b53e2dbb912(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_6891AA55F07EFEBF.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_6891aa55f07efebf(regime);
                    bencher.iter(|| rust_6891aa55f07efebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[28usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_6891AA55F07EFEBF.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_6891aa55f07efebf(regime);
                    bencher.iter(|| reference_6891aa55f07efebf(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(NATIVE_73CBE6EB8D94C151.benchmark_name(), *case),
                |bencher| {
                    let input = setup_native_73cbe6eb8d94c151(regime);
                    bencher.iter(|| native_73cbe6eb8d94c151(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73CBE6EB8D94C151.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73cbe6eb8d94c151(regime);
                    bencher.iter(|| rust_73cbe6eb8d94c151(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[29usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73CBE6EB8D94C151.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73cbe6eb8d94c151(regime);
                    bencher.iter(|| reference_73cbe6eb8d94c151(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_73F0ED474C3B969E.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_73f0ed474c3b969e(regime);
                    bencher.iter(|| rust_73f0ed474c3b969e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[30usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_73F0ED474C3B969E.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_73f0ed474c3b969e(regime);
                    bencher.iter(|| reference_73f0ed474c3b969e(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(RUST_8B287BEC70C79358.benchmark_name(), *case),
                |bencher| {
                    let input = setup_rust_8b287bec70c79358(regime);
                    bencher.iter(|| rust_8b287bec70c79358(input));
                },
            );
        }
        for (regime, case) in support::CASE_IDS.iter().enumerate() {
            let text = &ENTRIES[31usize].haystacks()[regime].1;
            group.throughput(criterion::Throughput::Bytes(text.len() as u64));
            group.bench_function(
                criterion::BenchmarkId::new(
                    REFERENCE_8B287BEC70C79358.benchmark_name(),
                    format!("{case}_competitive"),
                ),
                |bencher| {
                    let input = setup_reference_8b287bec70c79358(regime);
                    bencher.iter(|| reference_8b287bec70c79358(input));
                },
            );
        }
        group.finish();
    }
    metabench :: main ! (criterion = criterion_benchmarks , gungraun = { config = instruction_config () ; } , groups = { EXPRESSIONS { benchmarks = [RUST_2B3D828E5FD8E2D2 , REFERENCE_2B3D828E5FD8E2D2 , RUST_32467218A4FF1662 , REFERENCE_32467218A4FF1662 , RUST_34FE345E0AC35282 , REFERENCE_34FE345E0AC35282 , RUST_63938A611BCC6D81 , REFERENCE_63938A611BCC6D81 , RUST_69FCB0F9177C540D , REFERENCE_69FCB0F9177C540D , RUST_A67DCE5C533A1623 , REFERENCE_A67DCE5C533A1623 , RUST_AC9A916A9302BF6F , REFERENCE_AC9A916A9302BF6F , RUST_ACD2FAF9C3D3CCD1 , REFERENCE_ACD2FAF9C3D3CCD1 , RUST_B8D415B1DA66EFCB , REFERENCE_B8D415B1DA66EFCB , RUST_CC13BEC4D81DCAA7 , REFERENCE_CC13BEC4D81DCAA7 , RUST_D5F82C3C044DC91D , REFERENCE_D5F82C3C044DC91D , RUST_F4FF3ACB95A3D408 , REFERENCE_F4FF3ACB95A3D408 , NATIVE_7618356DB7ED17A9 , RUST_7618356DB7ED17A9 , REFERENCE_7618356DB7ED17A9 , NATIVE_0C9761EE321E32F6 , RUST_0C9761EE321E32F6 , REFERENCE_0C9761EE321E32F6 , NATIVE_D2D7339242F19D8B , RUST_D2D7339242F19D8B , REFERENCE_D2D7339242F19D8B , NATIVE_C912089B508CFC83 , RUST_C912089B508CFC83 , REFERENCE_C912089B508CFC83 , RUST_93223EB374A8E2C2 , REFERENCE_93223EB374A8E2C2 , NATIVE_5937297A424B6D50 , RUST_5937297A424B6D50 , REFERENCE_5937297A424B6D50 , RUST_3302633037C529F1 , REFERENCE_3302633037C529F1 , NATIVE_BC93465D3A617F0C , RUST_BC93465D3A617F0C , REFERENCE_BC93465D3A617F0C , RUST_EB64B4408898CF18 , REFERENCE_EB64B4408898CF18 , NATIVE_FF260267774C5EC8 , RUST_FF260267774C5EC8 , REFERENCE_FF260267774C5EC8 , RUST_0962F32AD9986023 , REFERENCE_0962F32AD9986023 , RUST_0C3985B8F0E2FB3F , REFERENCE_0C3985B8F0E2FB3F , RUST_4DCABD4755021FFD , REFERENCE_4DCABD4755021FFD , RUST_52A7F58B58652FE3 , REFERENCE_52A7F58B58652FE3 , RUST_5F7D17649D74F368 , REFERENCE_5F7D17649D74F368 , RUST_65AB7B53E2DBB912 , REFERENCE_65AB7B53E2DBB912 , RUST_6891AA55F07EFEBF , REFERENCE_6891AA55F07EFEBF , NATIVE_73CBE6EB8D94C151 , RUST_73CBE6EB8D94C151 , REFERENCE_73CBE6EB8D94C151 , RUST_73F0ED474C3B969E , REFERENCE_73F0ED474C3B969E , RUST_8B287BEC70C79358 , REFERENCE_8B287BEC70C79358] , } , } ,);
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
